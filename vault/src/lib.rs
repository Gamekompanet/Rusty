//! Local, independently encrypted vault. No networking, no browser-page integration.
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{aead::{Aead, Payload}, KeyInit, XChaCha20Poly1305, XNonce};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, path::{Path, PathBuf}};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};
const MAGIC: &[u8;8] = b"RUSTYV01";
const HEADER: usize = 8 + 16 + 24;
const MAX_FILE: usize = 8*1024*1024;
const MAX_RECORDS: usize = 500;
#[derive(Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub title: String, pub site: String, pub email: String, pub login: String,
    pub password: String, pub notes: String,
}
impl Entry {
    fn valid(&self)->bool {
        !self.title.trim().is_empty() && [&self.title,&self.site,&self.email,&self.login,&self.password,&self.notes].iter()
          .all(|s|s.len()<=4096 && !s.contains('\0'))
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error { Weak, Wrong, Corrupt, Storage, Busy, Exists, Missing, Invalid }
pub struct Vault {
    path: PathBuf, _lock: File, key: Zeroizing<[u8;32]>, salt: [u8;16], records: Vec<Entry>,
}
fn random<const N:usize>()->Result<[u8;N],Error>{let mut a=[0;N];OsRng.try_fill_bytes(&mut a).map_err(|_|Error::Storage)?;Ok(a)}
fn derive(password:&str,salt:&[u8;16])->Result<Zeroizing<[u8;32]>,Error>{
    if password.len()>4096 || password.is_empty(){return Err(Error::Wrong)}
    let mut key=Zeroizing::new([0u8;32]);
    let params=Params::new(65536,3,1,Some(32)).map_err(|_|Error::Storage)?;
    Argon2::new(Algorithm::Argon2id,Version::V0x13,params)
        .hash_password_into(password.as_bytes(),salt,&mut *key).map_err(|_|Error::Storage)?;
    Ok(key)
}
pub fn exists(dir:&Path)->bool{dir.join("vault.bin").exists()}
fn claim(dir:&Path)->Result<File,Error>{
    fs::create_dir_all(dir).map_err(|_|Error::Storage)?;
    let mut opts=OpenOptions::new();opts.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.mode(0o600); }
    let file=opts.open(dir.join("vault.lock")).map_err(|_|Error::Storage)?;
    fs2::FileExt::try_lock_exclusive(&file).map_err(|_|Error::Busy)?;
    Ok(file)
}
impl Vault {
    pub fn create(dir:&Path,password:&str)->Result<Self,Error>{
        let lower=Zeroizing::new(password.to_lowercase());
        let chars=Zeroizing::new(password.chars().collect::<Vec<char>>());
        let repeated=(1..=4).any(|n|chars.len()%n==0&&chars.iter().enumerate().all(|(i,c)|*c==chars[i%n]));
        // A minimum length is not a strength guarantee; reject a few especially obvious patterns.
        if chars.len()<12 || password.len()>4096 || password.trim().is_empty() || repeated ||
            ["123456789012","012345678901","qwertyuiopasdf","password1234","passwordpassword","1234567890123456"].contains(&lower.as_str()) { return Err(Error::Weak) }
        let lock=claim(dir)?;
        let path=dir.join("vault.bin");if path.exists(){return Err(Error::Exists)}
        let salt=random()?;let key=derive(password,&salt)?;
        let v=Self{path,_lock:lock,key,salt,records:Vec::new()};v.write(&v.records,true)?;Ok(v)
    }
    pub fn open(dir:&Path,password:&str)->Result<Self,Error>{
        let lock=claim(dir)?;let path=dir.join("vault.bin");
        let file=File::open(&path).map_err(|e|if e.kind()==std::io::ErrorKind::NotFound{Error::Missing}else{Error::Storage})?;
        let mut bytes=Vec::new();file.take((MAX_FILE+1) as u64).read_to_end(&mut bytes).map_err(|_|Error::Storage)?;
        if bytes.len()<HEADER+16||bytes.len()>MAX_FILE||&bytes[..8]!=MAGIC{return Err(Error::Corrupt)}
        let salt:[u8;16]=bytes[8..24].try_into().map_err(|_|Error::Corrupt)?;
        let key=derive(password,&salt)?;
        let plain=Zeroizing::new(XChaCha20Poly1305::new((&*key).into()).decrypt(XNonce::from_slice(&bytes[24..48]),Payload{msg:&bytes[HEADER..],aad:&bytes[..24]}).map_err(|_|Error::Wrong)?);
        let records:Vec<Entry>=serde_json::from_slice(&plain).map_err(|_|Error::Corrupt)?;
        if records.len()>MAX_RECORDS||records.iter().any(|e|!e.valid()){return Err(Error::Corrupt)}
        Ok(Self{path,_lock:lock,key,salt,records})
    }
    fn write(&self,records:&[Entry],create:bool)->Result<(),Error>{
        let plain=Zeroizing::new(serde_json::to_vec(records).map_err(|_|Error::Invalid)?);
        if plain.len()+HEADER+16>MAX_FILE{return Err(Error::Invalid)}
        let nonce=random::<24>()?;let mut output=MAGIC.to_vec();output.extend_from_slice(&self.salt);
        let cipher=XChaCha20Poly1305::new((&*self.key).into()).encrypt(XNonce::from_slice(&nonce),Payload{msg:&plain,aad:&output}).map_err(|_|Error::Storage)?;
        output.extend_from_slice(&nonce);output.extend_from_slice(&cipher);
        let dir=self.path.parent().ok_or(Error::Storage)?;
        let mut temp=tempfile::NamedTempFile::new_in(dir).map_err(|_|Error::Storage)?;
        temp.write_all(&output).and_then(|_|temp.as_file().sync_all()).map_err(|_|Error::Storage)?;
        if create {temp.persist_noclobber(&self.path).map_err(|_|Error::Storage)?;} else {temp.persist(&self.path).map_err(|_|Error::Storage)?;}
        #[cfg(unix)] { let _=File::open(dir).and_then(|f|f.sync_all()); }
        Ok(())
    }
    pub fn records(&self)->&[Entry]{&self.records}
    pub fn put(&mut self,index:Option<usize>,entry:Entry)->Result<(),Error>{
        if !entry.valid(){return Err(Error::Invalid)}
        let mut next=self.records.clone();
        match index{Some(i) if i<next.len()=>next[i]=entry,None if next.len()<MAX_RECORDS=>next.push(entry),_=>return Err(Error::Invalid)}
        self.write(&next,false)?;self.records=next;Ok(())
    }
    pub fn remove(&mut self,index:usize)->Result<(),Error>{
        if index>=self.records.len(){return Err(Error::Invalid)}
        let mut next=self.records.clone();next.remove(index);self.write(&next,false)?;self.records=next;Ok(())
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn encrypted_roundtrip_wrong_password_tamper_and_lock(){
        let d=tempfile::tempdir().unwrap();let p=d.path();let master="correct horse battery staple";
        assert!(matches!(Vault::create(p,"short"),Err(Error::Weak)));
        let mut v=Vault::create(p,master).unwrap();
        assert!(matches!(Vault::open(p,master),Err(Error::Busy)));
        v.put(None,Entry{title:"Private title".into(),site:"example.org".into(),email:"test@example.org".into(),password:"unique-secret-123".into(),notes:"private notes".into(),login:String::new()}).unwrap();
        let data=fs::read(p.join("vault.bin")).unwrap();
        for secret in [master,"unique-secret-123","test@example.org","Private title","private notes"]{assert!(!data.windows(secret.len()).any(|x|x==secret.as_bytes()));}
        drop(v);
        assert!(matches!(Vault::open(p,"incorrect master"),Err(Error::Wrong)));
        assert!(matches!(Vault::create(p,master),Err(Error::Exists)));
        let mut v=Vault::open(p,master).unwrap();assert_eq!(v.records()[0].password,"unique-secret-123");
        v.put(Some(0),Entry{title:"updated".into(),password:"new secret".into(),site:String::new(),email:String::new(),login:String::new(),notes:String::new()}).unwrap();
        let updated=fs::read(p.join("vault.bin")).unwrap();assert_ne!(&data[24..48],&updated[24..48]);
        v.remove(0).unwrap();drop(v);assert!(Vault::open(p,master).unwrap().records().is_empty());
        let mut corrupt=updated;let n=corrupt.len();corrupt[n-1]^=1;fs::write(p.join("vault.bin"),&corrupt).unwrap();
        assert!(matches!(Vault::open(p,master),Err(Error::Wrong)));assert_eq!(fs::read(p.join("vault.bin")).unwrap(),corrupt);
    }
}
