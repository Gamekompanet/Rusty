use super::*;
use rusty_vault::{Entry,Error,Vault};
use zeroize::Zeroizing;
use serde::Deserialize;
#[derive(Deserialize)]struct Unlock{password:String,confirm:String}
impl Drop for Unlock{fn drop(&mut self){use zeroize::Zeroize;self.password.zeroize();self.confirm.zeroize();}}
#[derive(Deserialize)]struct Save{index:Option<usize>,entry:Entry}
fn error(e:Error)->(&'static str,&'static str){match e{
 Error::Weak=>("Мастер-пароль должен содержать минимум 12 символов.","Use a master password of at least 12 characters."),
 Error::Wrong=>("Неверный пароль или хранилище повреждено.","Incorrect password or damaged vault."),
 Error::Corrupt=>("Хранилище повреждено. Оно не будет перезаписано.","Vault damaged. It will not be overwritten."),
 Error::Busy=>("Хранилище уже открыто в другом окне.","Vault is already open in another window."),
 Error::Invalid=>("Укажите название и проверьте длину полей.","Enter a title and check field lengths."),
 Error::Exists=>("Хранилище уже существует. Откройте его заново.","Vault exists. Reopen it."),
 Error::Missing=>("Хранилище не найдено.","Vault not found."),
 Error::Storage=>("Не удалось сохранить или прочитать файл.","Unable to save or read the file.")}}
impl App{
 pub fn vault_reply(&self, data:serde_json::Value){
    let script=Zeroizing::new(format!("if(window.vaultUpdate)window.vaultUpdate({data})"));
    let _=self.chrome.evaluate_script(&script);
 }
 fn vault_error(&self,e:Error){let(ru,en)=error(e);self.vault_reply(serde_json::json!({"error":if self.settings.lang=="en"{en}else{ru}}));}
 pub fn vault_status(&self){
   match &self.vault {
     Some(v)=>self.vault_reply(serde_json::json!({"mode":"list","titles":v.records().iter().map(|e|&e.title).collect::<Vec<_>>()})),
     None=>self.vault_reply(serde_json::json!({"mode":if rusty_vault::exists(&self.dir){"unlock"}else{"create"}})),
   }
 }
 pub fn vault_command(&mut self,cmd:&str,value:String){
   let value=Zeroizing::new(value);
   if self.panel!="vault"{return}
   if !self.vault_privacy{self.vault_reply(serde_json::json!({"mode":"unavailable","error":if self.settings.lang=="en"{"Update Microsoft Edge WebView2 Runtime to use the vault safely."}else{"Обновите Microsoft Edge WebView2 Runtime для безопасного доступа к хранилищу."}}));return}
   self.vault_activity=Instant::now();
   match cmd{
    "vault_status"=>self.vault_status(),
    "vault_lock"=>{self.vault=None;self.vault_status();},
    "vault_unlock"=>{
      if self.vault.is_some(){return}
      let Ok(u)=serde_json::from_str::<Unlock>(&value)else{return};
      let new=!rusty_vault::exists(&self.dir);
      if new&&u.password!=u.confirm{self.vault_reply(serde_json::json!({"error":if self.settings.lang=="en"{"Passwords do not match."}else{"Пароли не совпадают."}}));return}
      let res=if new{Vault::create(&self.dir,&u.password)}else{Vault::open(&self.dir,&u.password)};
      match res{Ok(v)=>{self.vault=Some(v);self.vault_status()},Err(e)=>self.vault_error(e)}
    },
    "vault_get"=>{if let Some(v)=&self.vault{if let Ok(i)=value.parse::<usize>(){if let Some(e)=v.records().get(i){
      // Serialize directly into a zeroized script: avoid an additional intermediate
      // value copy of every secret. Only the trusted local chrome receives this.
      if let Ok(entry)=serde_json::to_string(e){let entry=Zeroizing::new(entry);let script=Zeroizing::new(format!("if(window.vaultUpdate)window.vaultUpdate({{\"mode\":\"edit\",\"index\":{i},\"entry\":{}}})",&*entry));let _=self.chrome.evaluate_script(&script);}
    }}}},
    "vault_save"=>{if let Some(v)=&mut self.vault{match serde_json::from_str::<Save>(&value){Ok(s)=>match v.put(s.index,s.entry){Ok(())=>self.vault_status(),Err(e)=>self.vault_error(e)},Err(_)=>self.vault_error(Error::Invalid)}}},
    "vault_delete"=>{if let (Some(v),Ok(i))=(&mut self.vault,value.parse::<usize>()){match v.remove(i){Ok(())=>self.vault_status(),Err(e)=>self.vault_error(e)}}},
    _=>{}
   }
 }
}
