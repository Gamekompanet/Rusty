use super::*;
use rusty_vault::{Entry,Error,Vault};
use zeroize::Zeroizing;
#[link(name="gtk-3")]extern "C"{
 fn gtk_widget_set_tooltip_text(w:P,t:*const c_char);
 fn gtk_entry_set_visibility(w:P,b:c_int);
 fn gtk_entry_set_input_purpose(w:P,purpose:c_int);
 fn gtk_combo_box_text_new()->P;fn gtk_combo_box_text_append_text(w:P,t:*const c_char);
 fn gtk_combo_box_get_active(w:P)->c_int;fn gtk_combo_box_set_active(w:P,i:c_int);
 fn gtk_dialog_response(w:P,r:c_int);
}
#[link(name="glib-2.0")]extern "C"{fn g_source_remove(id:c_uint)->c_int;}
thread_local!{static ACTIVE:Cell<bool>=const{Cell::new(false)};}
pub unsafe fn toolbar(bar:P){
 if !is_a(bar,gtk_box_get_type())||children(bar).iter().any(|&w|text(gtk_widget_get_name(w))=="rusty-vault-entry"){return}
 let before=children(bar).len();
 let button=gtk_button_new_with_label(c"🔑".as_ptr());
 gtk_widget_set_name(button,c"rusty-vault-entry".as_ptr());
 gtk_widget_set_tooltip_text(button,c(tr("Пароли","Passwords")).as_ptr());
 atk_object_set_name(gtk_widget_get_accessible(button),c(tr("Пароли","Passwords")).as_ptr());
 gtk_box_pack_start(bar,button,0,0,0);gtk_box_reorder_child(bar,button,before.saturating_sub(2) as c_int);
 g_signal_connect_data(button,c"clicked".as_ptr(),clicked as *const() as P,null_mut(),null_mut(),0);
 gtk_widget_show_all(button);
}
fn error(e:Error)->&'static str{match e{
 Error::Weak=>tr("Придумайте длинный мастер-пароль: минимум 12 символов.","Use a long master password: at least 12 characters."),
 Error::Wrong=>tr("Неверный пароль или хранилище повреждено.","Incorrect password or damaged vault."),
 Error::Corrupt=>tr("Хранилище повреждено. Оно не будет перезаписано.","Vault damaged. It will not be overwritten."),
 Error::Busy=>tr("Хранилище уже открыто в другом окне.","Vault is already open in another window."),
 Error::Invalid=>tr("Укажите название и проверьте длину полей.","Enter a title and check field lengths."),
 Error::Exists=>tr("Хранилище уже существует. Откройте его заново.","Vault exists. Reopen it."),
 Error::Missing=>tr("Хранилище не найдено.","Vault not found."),
 Error::Storage=>tr("Не удалось сохранить или прочитать файл.","Unable to save or read the file.")}}
unsafe fn make(parent:P,title:&str)->(P,P){
 let d=gtk_dialog_new();gtk_widget_set_name(d,c"rusty-theme-dialog".as_ptr());
 gtk_window_set_title(d,c(title).as_ptr());
 if is_a(parent,gtk_window_get_type()){gtk_window_set_transient_for(d,parent)}
 gtk_window_set_modal(d,1);gtk_window_set_default_size(d,490,-1);
 let b=gtk_box_new(1,10);
 gtk_widget_set_margin_start(b,18);gtk_widget_set_margin_end(b,18);gtk_widget_set_margin_top(b,16);gtk_widget_set_margin_bottom(b,12);
 gtk_box_pack_start(gtk_dialog_get_content_area(d),b,1,1,0);(d,b)
}
unsafe fn field(b:P,label:&str,value:&str,secret:bool)->P{
 add_label(b,label);let w=gtk_entry_new();gtk_entry_set_max_length(w,1024);gtk_entry_set_text(w,c(value).as_ptr());
 if secret{gtk_entry_set_visibility(w,0);gtk_entry_set_input_purpose(w,8);}
 atk_object_set_name(gtk_widget_get_accessible(w),c(label).as_ptr());
 gtk_box_pack_start(b,w,0,1,0);w
}
unsafe fn value(w:P)->String{text(gtk_entry_get_text(w))}
unsafe fn status(b:P)->P{let s=gtk_label_new(c"".as_ptr());gtk_label_set_xalign(s,0.);gtk_label_set_line_wrap(s,1);gtk_box_pack_start(b,s,0,1,0);s}
unsafe fn button(d:P,label:&str,code:c_int,primary:bool){let w=gtk_dialog_add_button(d,c(label).as_ptr(),code);if primary{gtk_widget_set_name(w,c"rusty-theme-apply".as_ptr());}}
unsafe extern "C" fn expire(d:P)->c_int{gtk_dialog_response(d,-99);0}
unsafe fn run(d:P)->c_int{
 gtk_widget_show_all(d);let id=g_timeout_add(300_000,expire,d);let r=gtk_dialog_run(d);
 if r != -99{g_source_remove(id);}r
}
unsafe fn unlock(parent:P)->Option<Vault>{
 let new=!rusty_vault::exists(&profile());let (d,b)=make(parent,tr("Пароли Rusty","Rusty passwords"));
 add_label(b,if new{tr("Создайте мастер-пароль. Минимум 12 символов. Без него восстановить записи невозможно.","Create a master password (12+ characters). It cannot be recovered.")}else{tr("Введите мастер-пароль для доступа к записям.","Enter your master password to unlock.")});
 let pass=field(b,tr("Мастер-пароль","Master password"),"",true);
 let repeat=if new{field(b,tr("Повторите пароль","Confirm password"),"",true)}else{null_mut()};
 let s=status(b);button(d,tr("Отмена","Cancel"),-7,false);button(d,if new{tr("Создать","Create")}else{tr("Открыть","Unlock")},1,true);
 let mut result=None;
 while run(d)==1{
   let p=Zeroizing::new(value(pass));let q=if new{Zeroizing::new(value(repeat))}else{Zeroizing::new(String::new())};
   gtk_entry_set_text(pass,c"".as_ptr());if new{gtk_entry_set_text(repeat,c"".as_ptr());}
   if new&&*p!=*q{gtk_label_set_text(s,c(tr("Пароли не совпадают.","Passwords do not match.")).as_ptr());continue}
   match if new{Vault::create(&profile(),&p)}else{Vault::open(&profile(),&p)}{
      Ok(v)=>{result=Some(v);break},Err(e)=>gtk_label_set_text(s,c(error(e)).as_ptr())
   }
 }
 gtk_widget_destroy(d);result
}
unsafe extern "C" fn reveal(toggle:P,entry:P){gtk_entry_set_visibility(entry,gtk_toggle_button_get_active(toggle));}
unsafe fn edit(parent:P,v:&mut Vault,index:Option<usize>)->bool{
 let old=index.and_then(|i|v.records().get(i)).cloned().unwrap_or_default();
 let(d,b)=make(parent,if index.is_none(){tr("Новая запись","New entry")}else{tr("Редактировать запись","Edit entry")});
 let title=field(b,tr("Название","Title"),&old.title,false);
 let site=field(b,tr("Сайт","Website"),&old.site,false);
 let email=field(b,tr("Электронная почта","Email"),&old.email,false);
 let login=field(b,tr("Логин","Username"),&old.login,false);
 let pass=field(b,tr("Пароль","Password"),&old.password,true);
 let show=gtk_check_button_new_with_label(c(tr("Показать пароль","Show password")).as_ptr());gtk_box_pack_start(b,show,0,1,0);
 g_signal_connect_data(show,c"toggled".as_ptr(),reveal as *const() as P,pass,null_mut(),0);
 let notes=field(b,tr("Другие данные / заметка","Other data / note"),&old.notes,true);
 let show_note=gtk_check_button_new_with_label(c(tr("Показать заметку","Show note")).as_ptr());gtk_box_pack_start(b,show_note,0,1,0);
 g_signal_connect_data(show_note,c"toggled".as_ptr(),reveal as *const() as P,notes,null_mut(),0);
 let s=status(b);button(d,tr("Отмена","Cancel"),-7,false);button(d,tr("Сохранить","Save"),1,true);
 let mut timedout=false;
 loop{let r=run(d);if r!=1{timedout=r==-99;break}
 let e=Entry{title:value(title),site:value(site),email:value(email),login:value(login),password:value(pass),notes:value(notes)};
 match v.put(index,e){Ok(())=>break,Err(e)=>gtk_label_set_text(s,c(error(e)).as_ptr())}
 }
 for w in [title,site,email,login,pass,notes]{gtk_entry_set_text(w,c"".as_ptr());}gtk_widget_destroy(d);timedout
}
unsafe fn confirm(parent:P)->c_int{
 let(d,b)=make(parent,tr("Удалить запись?","Delete entry?"));add_label(b,tr("Запись будет удалена из хранилища.","This entry will be removed from the vault."));
 button(d,tr("Отмена","Cancel"),-7,false);button(d,tr("Удалить","Delete"),1,false);let r=run(d);gtk_widget_destroy(d);r
}
unsafe fn show_vault(parent:P,mut v:Vault){
 let mut message="";
 loop{
  let(d,b)=make(parent,tr("Пароли Rusty","Rusty passwords"));
  add_label(b,tr("Локальное зашифрованное хранилище • закрытие блокирует доступ","Local encrypted vault • closing locks access"));
  let combo=gtk_combo_box_text_new();atk_object_set_name(gtk_widget_get_accessible(combo),c(tr("Записи","Entries")).as_ptr());
  for e in v.records(){gtk_combo_box_text_append_text(combo,c(&e.title).as_ptr())}
  if !v.records().is_empty(){gtk_combo_box_set_active(combo,0)}else{add_label(b,tr("Пока нет записей. Добавьте первую.","No entries yet. Add your first one."));}
  gtk_box_pack_start(b,combo,0,1,0);add_label(b,message);
  button(d,tr("Заблокировать","Lock"),-7,false);button(d,tr("Добавить","Add"),1,true);
  if !v.records().is_empty(){button(d,tr("Открыть запись","Open entry"),2,false);button(d,tr("Удалить","Delete"),3,false)}
  let r=run(d);let i=gtk_combo_box_get_active(combo);gtk_widget_destroy(d);message="";
  match r{
    1=>{if edit(parent,&mut v,None){break}},
    2 if i>=0=>{if edit(parent,&mut v,Some(i as usize)){break}},
    3 if i>=0=>{let r=confirm(parent);if r==-99{break}if r==1{if let Err(e)=v.remove(i as usize){message=error(e)}}},
    _=>break
  }
 }
}
unsafe extern "C" fn clicked(w:P,_:P){
 if ACTIVE.with(|a|a.replace(true)){return}
 let parent=gtk_widget_get_toplevel(w);g_object_ref(parent);
 if let Some(v)=unlock(parent){show_vault(parent,v)}
 g_object_unref(parent);ACTIVE.with(|a|a.set(false));
}
