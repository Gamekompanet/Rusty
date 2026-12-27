// Rust native core used by the Android Activity. The web engine itself is Android WebView.
use jni::{JNIEnv,objects::{JClass,JString},sys::jstring};
use rusty_vault::{Vault,Entry,Error};
use serde_json::{Value,json};
use std::{path::Path,sync::Mutex};
use zeroize::{Zeroize,Zeroizing};
#[derive(serde::Deserialize)]struct Unlock{password:String,confirm:String}
impl Drop for Unlock{fn drop(&mut self){self.password.zeroize();self.confirm.zeroize();}}
#[derive(serde::Deserialize)]struct Put{index:Option<usize>,entry:Entry}
static VAULT:Mutex<Option<Vault>>=Mutex::new(None);
fn target(s:&str)->String{
 let s=s.trim();let lo=s.to_lowercase();if s.is_empty(){return String::new()}
 if !s.chars().any(char::is_whitespace){
  if lo.starts_with("https://")||lo.starts_with("http://"){return s.into()}
  let host=s.split(['/','?','#']).next().unwrap_or("");
  if !host.contains('@')&&!s.contains("://")&&(host.contains('.')||host.split(':').next()==Some("localhost")||host.starts_with('[')){return format!("https://{s}")}
 }
 let mut q=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric(){q.push(b as char)}else{q.push_str(&format!("%{b:02X}"))}}
 format!("https://duckduckgo.com/?q={q}")
}
fn status(v:&Option<Vault>,dir:&Path)->Value{
 if let Some(v)=v{json!({"mode":"list","titles":v.records().iter().map(|e|&e.title).collect::<Vec<_>>()})}
 else{json!({"mode":if rusty_vault::exists(dir){"unlock"}else{"create"}})}
}
fn err(e:Error)->Value{json!({"error":match e{Error::Weak=>"weak",Error::Wrong=>"wrong",Error::Corrupt=>"corrupt",Error::Busy=>"busy",Error::Exists=>"exists",Error::Missing=>"missing",Error::Storage=>"storage",Error::Invalid=>"invalid"}})}
fn call(dir:&Path,cmd:&str,payload:&str)->Value{
 let Ok(mut guard)=VAULT.lock() else{return json!({"error":"storage"})};
 let v=&mut *guard;
 match cmd{
  "lock"=>{*v=None;status(v,dir)},
  "status"=>status(v,dir),
  "unlock"=>{
    if v.is_some(){return status(v,dir)}
    let Ok(data)=serde_json::from_str::<Unlock>(payload)else{return err(Error::Invalid)};
    let p=&data.password;let c=&data.confirm;
    let new=!rusty_vault::exists(dir);
    if new&&p!=c{return json!({"error":"mismatch"})}
    match if new{Vault::create(dir,p)}else{Vault::open(dir,p)}{Ok(vault)=>{*v=Some(vault);status(v,dir)},Err(e)=>err(e)}
  },
  "get"=>{
    let Some(vault)=v else{return status(v,dir)};let Some(i)=payload.parse::<usize>().ok()else{return err(Error::Invalid)};
    match vault.records().get(i){Some(e)=>json!({"mode":"edit","index":i,"entry":e}),None=>err(Error::Invalid)}
  },
  "put"=>{
    let Some(vault)=v else{return status(v,dir)};let Ok(data)=serde_json::from_str::<Put>(payload)else{return err(Error::Invalid)};
    match vault.put(data.index,data.entry){Ok(())=>status(v,dir),Err(e)=>err(e)}
  },
  "delete"=>{
    let Some(vault)=v else{return status(v,dir)};let Some(i)=payload.parse::<usize>().ok()else{return err(Error::Invalid)};
    match vault.remove(i){Ok(())=>status(v,dir),Err(e)=>err(e)}
  },
  _=>err(Error::Invalid)
 }
}
fn read(env:&mut JNIEnv,s:&JString)->Option<String>{env.get_string(s).ok().map(|v|v.into())}
#[no_mangle]pub extern "system" fn Java_com_gamekompanet_rusty_MainActivity_nativeTarget(mut env:JNIEnv,_:JClass,s:JString)->jstring{
 let s=read(&mut env,&s).unwrap_or_default();env.new_string(target(&s)).map(|s|s.into_raw()).unwrap_or(std::ptr::null_mut())
}
#[no_mangle]pub extern "system" fn Java_com_gamekompanet_rusty_MainActivity_nativeVault(mut env:JNIEnv,_:JClass,dir:JString,cmd:JString,payload:JString)->jstring{
 let dir=read(&mut env,&dir).unwrap_or_default();let cmd=read(&mut env,&cmd).unwrap_or_default();let payload=Zeroizing::new(read(&mut env,&payload).unwrap_or_default());
 let result=Zeroizing::new(call(Path::new(&dir),&cmd,&payload).to_string());
 env.new_string(&*result).map(|s|s.into_raw()).unwrap_or(std::ptr::null_mut())
}
#[cfg(test)]mod tests{use super::*;#[test]fn address(){assert_eq!(target("example.org"),"https://example.org");assert_eq!(target("a b"),"https://duckduckgo.com/?q=a%20b");assert!(target("javascript:alert(1)").starts_with("https://duckduckgo.com/"));}}
