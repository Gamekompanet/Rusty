// Rusty appearance extension, loaded via GTK3's supported per-application module API.
// The original 0.6.2 Rusty executable and all non-appearance functionality are retained.
use std::{cell::{Cell,RefCell},ffi::{c_char,c_int,c_uint,c_void,CStr,CString},fs,path::{Path,PathBuf},ptr::null_mut,os::unix::ffi::OsStrExt};
mod vault_ui;
mod bookmarks;
mod fullscreen;
mod tab_plus;
type P=*mut c_void;
#[repr(C)]struct List{data:P,next:*mut List,prev:*mut List}
#[repr(C)]#[derive(Clone,Copy)]struct Rgba{red:f64,green:f64,blue:f64,alpha:f64}
#[link(name="gtk-3")]
extern "C"{
 fn gtk_window_list_toplevels()->*mut List; fn gtk_container_get_children(w:P)->*mut List;
 fn gtk_container_get_type()->usize;fn gtk_box_get_type()->usize;fn gtk_label_get_type()->usize;fn gtk_window_get_type()->usize;
 fn gtk_widget_get_name(w:P)->*const c_char;fn gtk_widget_set_name(w:P,n:*const c_char);fn gtk_widget_get_toplevel(w:P)->P;
 fn gtk_widget_get_accessible(w:P)->P; fn gtk_widget_show_all(w:P);fn gtk_widget_destroy(w:P);fn gtk_widget_set_hexpand(w:P,b:c_int);
 fn gtk_widget_set_margin_start(w:P,n:c_int);fn gtk_widget_set_margin_end(w:P,n:c_int);fn gtk_widget_set_margin_top(w:P,n:c_int);fn gtk_widget_set_margin_bottom(w:P,n:c_int);
 fn gtk_widget_set_size_request(w:P,x:c_int,y:c_int);
 fn gtk_box_new(orientation:c_int,spacing:c_int)->P;fn gtk_box_pack_start(b:P,w:P,expand:c_int,fill:c_int,padding:c_uint);
 fn gtk_box_reorder_child(b:P,w:P,pos:c_int);
 fn gtk_button_new_with_label(s:*const c_char)->P;fn gtk_button_set_label(w:P,s:*const c_char);
 fn gtk_label_new(s:*const c_char)->P;fn gtk_label_set_text(w:P,s:*const c_char);fn gtk_label_get_text(w:P)->*const c_char;
 fn gtk_label_get_label(w:P)->*const c_char;fn gtk_label_set_markup(w:P,s:*const c_char);fn gtk_label_set_xalign(w:P,x:f32);fn gtk_label_set_line_wrap(w:P,b:c_int);
 fn gtk_entry_new()->P;fn gtk_entry_set_text(w:P,s:*const c_char);fn gtk_entry_get_text(w:P)->*const c_char;fn gtk_entry_set_max_length(w:P,n:c_int);fn gtk_entry_set_width_chars(w:P,n:c_int);
 fn gtk_dialog_new()->P;fn gtk_dialog_get_content_area(w:P)->P;fn gtk_dialog_add_button(w:P,s:*const c_char,response:c_int)->P;fn gtk_dialog_run(w:P)->c_int;
 fn gtk_window_set_title(w:P,t:*const c_char);fn gtk_window_set_transient_for(w:P,parent:P);fn gtk_window_set_modal(w:P,b:c_int);fn gtk_window_set_default_size(w:P,x:c_int,y:c_int);fn gtk_window_set_resizable(w:P,b:c_int);
 fn gtk_color_button_new_with_rgba(c:*const Rgba)->P;fn gtk_color_chooser_get_rgba(w:P,c:*mut Rgba);fn gtk_color_chooser_set_rgba(w:P,c:*const Rgba);
 fn gtk_file_chooser_button_new(s:*const c_char,action:c_int)->P;fn gtk_file_chooser_button_set_width_chars(w:P,n:c_int);
 fn gtk_file_chooser_get_filename(w:P)->*mut c_char;fn gtk_file_chooser_set_filename(w:P,p:*const c_char)->c_int;
 fn gtk_file_filter_new()->P;fn gtk_file_filter_add_pixbuf_formats(f:P);fn gtk_file_filter_set_name(f:P,s:*const c_char);fn gtk_file_chooser_add_filter(w:P,f:P);
 fn gtk_check_button_new_with_label(s:*const c_char)->P;fn gtk_toggle_button_set_active(w:P,b:c_int);fn gtk_toggle_button_get_active(w:P)->c_int;
 fn gtk_css_provider_new()->P;fn gtk_css_provider_load_from_data(p:P,s:*const c_char,l:isize,e:*mut P)->c_int;
 fn gtk_style_context_add_provider_for_screen(screen:P,p:P,priority:c_uint);
}
#[link(name="atk-1.0")]extern "C"{fn atk_object_set_name(w:P,n:*const c_char);}
#[link(name="gdk-3")]extern "C"{fn gdk_screen_get_default()->P;}
#[link(name="gobject-2.0")]extern "C"{
 fn g_type_check_instance_is_a(w:P,t:usize)->c_int;fn g_object_ref(w:P)->P;fn g_object_unref(w:P);

 fn g_signal_connect_data(w:P,name:*const c_char,cb:P,data:P,destroy:P,flags:c_uint)->usize;
}
#[link(name="glib-2.0")]extern "C"{
 fn g_list_free(l:*mut List);fn g_free(p:P);fn g_error_free(p:P);
 fn g_idle_add(cb:unsafe extern "C" fn(P)->c_int,data:P)->c_uint;
 fn g_timeout_add(interval:c_uint,cb:unsafe extern "C" fn(P)->c_int,data:P)->c_uint;
}
#[link(name="gdk_pixbuf-2.0")]extern "C"{
 fn gdk_pixbuf_new_from_file_at_scale(path:*const c_char,width:c_int,height:c_int,preserve:c_int,error:*mut P)->P;
 fn gdk_pixbuf_savev(pix:P,path:*const c_char,typ:*const c_char,keys:*mut *mut c_char,values:*mut *mut c_char,error:*mut P)->c_int;
}
const DEFAULT:&str="#ff935e";
#[derive(Clone,Debug)]struct Theme{accent:String,wallpaper:bool}
impl Default for Theme{fn default()->Self{Self{accent:DEFAULT.into(),wallpaper:false}}}
thread_local!{
 static THEME:RefCell<Theme>=RefCell::new(Theme::default());
 static PROVIDER:Cell<P>=const{Cell::new(null_mut())};
 static EN:Cell<bool>=const{Cell::new(false)};
 static LOADED:Cell<bool>=const{Cell::new(false)};
}
fn c(s:&str)->CString{CString::new(s.replace('\0',"")).unwrap_or_default()}
unsafe fn text(p:*const c_char)->String{if p.is_null(){String::new()}else{CStr::from_ptr(p).to_string_lossy().into_owned()}}
fn profile()->PathBuf{
 std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(||std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join(".local/share")).join("rusty")
}
fn valid_color(s:&str)->bool{s.len()==7&&s.starts_with('#')&&s.as_bytes()[1..].iter().all(|b|b.is_ascii_hexdigit())}
fn rgb(s:&str)->[u8;3]{if !valid_color(s){return [255,147,94]}[u8::from_str_radix(&s[1..3],16).unwrap_or(255),u8::from_str_radix(&s[3..5],16).unwrap_or(147),u8::from_str_radix(&s[5..7],16).unwrap_or(94)]}
fn hover(s:&str)->String{let a=rgb(s);format!("#{:02x}{:02x}{:02x}",a[0]+((255-a[0]) as f64*0.22) as u8,a[1]+((255-a[1]) as f64*0.22) as u8,a[2]+((255-a[2]) as f64*0.22) as u8)}
fn contrast(s:&str)->&'static str{let a=rgb(s);if 0.299*a[0] as f64+0.587*a[1] as f64+0.114*a[2] as f64>150.0{"#181922"}else{"#ffffff"}}
fn rgba(s:&str)->Rgba{let a=rgb(s);Rgba{red:a[0] as f64/255.,green:a[1] as f64/255.,blue:a[2] as f64/255.,alpha:1.}}
fn load()->Theme{let mut t=Theme::default();if let Ok(s)=fs::read_to_string(profile().join("appearance.conf")){for l in s.lines(){if let Some(v)=l.strip_prefix("accent="){if valid_color(v){t.accent=v.to_lowercase()}}if l=="wallpaper=1"{t.wallpaper=true}}}t.wallpaper&=profile().join("wallpaper.png").is_file();t}
fn save(t:&Theme)->std::io::Result<()>{
 let p=profile();fs::create_dir_all(&p)?;let tmp=p.join("appearance.conf.tmp");fs::write(&tmp,format!("accent={}\nwallpaper={}\n",t.accent,if t.wallpaper{1}else{0}))?;fs::rename(tmp,p.join("appearance.conf"))
}
fn file_uri(p:&Path)->String{let mut out=String::from("file://");for &b in p.as_os_str().as_bytes(){if b.is_ascii_alphanumeric()||matches!(b,b'/'|b'-'|b'_'|b'.'|b'~'){out.push(b as char)}else{out.push_str(&format!("%{b:02X}"))}}out}
fn tr(ru:&'static str,en:&'static str)->&'static str{if EN.with(Cell::get){en}else{ru}}
unsafe fn is_a(w:P,t:usize)->bool{!w.is_null()&&g_type_check_instance_is_a(w,t)!=0}
unsafe fn children(w:P)->Vec<P>{if !is_a(w,gtk_container_get_type()){return vec![]}let list=gtk_container_get_children(w);let mut v=vec![];let mut cur=list;while !cur.is_null(){v.push((*cur).data);cur=(*cur).next;}g_list_free(list);v}
unsafe fn collect(w:P,out:&mut Vec<P>,depth:u32){if w.is_null()||depth>32||out.len()>2000{return}out.push(w);for ch in children(w){collect(ch,out,depth+1)}}
unsafe fn windows()->Vec<P>{let list=gtk_window_list_toplevels();let mut v=vec![];let mut cur=list;while !cur.is_null(){v.push((*cur).data);cur=(*cur).next;}g_list_free(list);v}
fn css(t:&Theme)->String{
 let a=&t.accent;let h=hover(a);let fg=contrast(a);
 let mut s=format!(r##"
button#rusty-tab-plus {{background:transparent;color:#c7c7d0;min-width:31px;min-height:28px;padding:0;border:0;border-radius:7px;font:20px Sans}}
button#rusty-tab-plus:hover,button#rusty-tab-plus:focus {{background:#343641;color:white}}
button#plus {{background:{a};color:{fg}}}
button#plus:hover {{background:{h};color:{fg}}}
#bar entry:focus,#sky entry:focus {{border-color:{a};caret-color:{a}}}
header tab:checked,notebook > header > tabs > tab:checked {{border-bottom-color:{a};box-shadow:none}}
#sky #site:hover,#sky combobox button:hover {{border-color:{a}}}
#downloads #openfile {{background:{a};color:{fg}}}
#downloads #openfile:hover {{background:{h};color:{fg}}}
#downloads progressbar progress {{background:{a}}}
#prefs switch:checked {{background:{a}}}
#prefs #state,#prefs #checknow {{color:{h}}}
#rusty-theme-entry {{font:bold 14px Sans;background:#30323d;color:#faf8f6;padding:6px 12px;border:1px solid #444651;border-radius:10px;min-height:26px}}
#rusty-theme-entry:hover {{border-color:{a};background:#3b3e4a}}
#rusty-theme-dialog {{background:#1e2028;color:#faf8f6}}
#rusty-theme-dialog label {{color:#eeeef2;font:14px Sans}}
#rusty-theme-dialog entry {{background:#15161c;color:#faf8f6;border:1px solid #444651}}
#rusty-theme-dialog button {{font:14px Sans;background:#30323d;color:#faf8f6;min-height:32px;padding:4px 12px;border-radius:9px;border:1px solid #444651}}
#rusty-theme-dialog button:hover {{border-color:{a}}}
#rusty-theme-dialog button#rusty-theme-apply {{background:{a};color:{fg};font:bold 14px Sans}}
#rusty-theme-dialog checkbutton check {{border:1px solid #666978;background:#30323d;border-radius:4px}}
#rusty-theme-dialog checkbutton check:checked {{background:{a};color:{fg}}}
"##);
 if t.wallpaper{let u=file_uri(&profile().join("wallpaper.png"));s.push_str(&format!("#sky {{background-image:linear-gradient(to bottom,rgba(15,16,24,.24),rgba(15,16,24,.24)),url(\"{u}\");background-size:cover,cover;background-position:center,center;background-repeat:no-repeat;}}\n"));}
 s
}
unsafe fn apply(t:&Theme){
 let screen=gdk_screen_get_default();if screen.is_null(){return}
 let p=PROVIDER.with(|p|{if p.get().is_null(){let n=gtk_css_provider_new();gtk_style_context_add_provider_for_screen(screen,n,810);p.set(n);}p.get()});
 let style=c(&css(t));let mut error=null_mut();let ok=gtk_css_provider_load_from_data(p,style.as_ptr(),-1,&mut error);if !error.is_null(){g_error_free(error)}if ok==0{eprintln!("rusty appearance: CSS rejected");}
 THEME.with(|x|*x.borrow_mut()=t.clone());
}
unsafe fn refresh_logo(w:P,t:&Theme){
 if is_a(w,gtk_label_get_type())&&text(gtk_label_get_text(w))=="rusty."{
  let markup=format!("<span foreground='#faf5f2' weight='heavy' size='48000' letter_spacing='-3000'>rusty<span foreground='{}'>.</span></span>",t.accent);
  if text(gtk_label_get_label(w))!=markup{gtk_label_set_markup(w,c(&markup).as_ptr())}
 }
}
unsafe fn add_pref(pref:P){
 let mut list=vec![];collect(pref,&mut list,0);
 let english=list.iter().any(|&w|is_a(w,gtk_label_get_type())&&text(gtk_label_get_text(w))=="Settings");
 EN.with(|e|e.set(english));
 if let Some(&button)=list.iter().find(|&&w|text(gtk_widget_get_name(w))=="rusty-theme-entry"){
    gtk_button_set_label(button,c(tr("Тема оформления  ›","Appearance  ›")).as_ptr());return
 }
 let host=if is_a(pref,gtk_box_get_type()){pref}else{list.into_iter().find(|&w|is_a(w,gtk_box_get_type())).unwrap_or(null_mut())};
 if host.is_null(){return}
 let b=gtk_button_new_with_label(c(tr("Тема оформления  ›","Appearance  ›")).as_ptr());gtk_widget_set_name(b,c"rusty-theme-entry".as_ptr());gtk_widget_set_hexpand(b,1);
 gtk_box_pack_start(host,b,0,1,0);gtk_box_reorder_child(host,b,2);
 g_signal_connect_data(b,c"clicked".as_ptr(),open_dialog as *const() as P,null_mut(),null_mut(),0);
 gtk_widget_show_all(b);eprintln!("rusty appearance: settings entry added");
}
unsafe extern "C" fn scan(_:P)->c_int{
 if !LOADED.with(Cell::get) && !gdk_screen_get_default().is_null(){LOADED.with(|x|x.set(true));apply(&load());}
 let t=THEME.with(|x|x.borrow().clone());
 let mut all=vec![];for w in windows(){collect(w,&mut all,0)}
 // Widget construction can synchronously emit signals. Hold references during the scan
 // so inserting a preference row or updating label markup cannot invalidate pointers.
 for &w in &all{g_object_ref(w);}
 for &w in &all{let name=text(gtk_widget_get_name(w));if name=="prefs"{add_pref(w)}if name=="bar"{vault_ui::toolbar(w);bookmarks::toolbar(w);fullscreen::install(w)}refresh_logo(w,&t);}
 tab_plus::install(&all);
 for w in all{g_object_unref(w);}
 1
}
unsafe extern "C" fn color_set(button:P,entry:P){let mut v=Rgba{red:0.,green:0.,blue:0.,alpha:1.};gtk_color_chooser_get_rgba(button,&mut v);let val=format!("#{:02x}{:02x}{:02x}",(v.red.clamp(0.,1.)*255.).round() as u8,(v.green.clamp(0.,1.)*255.).round() as u8,(v.blue.clamp(0.,1.)*255.).round() as u8);gtk_entry_set_text(entry,c(&val).as_ptr());}
unsafe extern "C" fn hex_changed(entry:P,color:P){let v=text(gtk_entry_get_text(entry));if valid_color(&v){let r=rgba(&v);gtk_color_chooser_set_rgba(color,&r);}}
unsafe extern "C" fn file_set(_:P,standard:P){gtk_toggle_button_set_active(standard,0);}
unsafe fn add_label(b:P,s:&str){let w=gtk_label_new(c(s).as_ptr());gtk_label_set_xalign(w,0.);gtk_label_set_line_wrap(w,1);gtk_box_pack_start(b,w,0,1,0);}
unsafe fn normalize_image(path:&Path)->Result<(),String>{
 let m=fs::metadata(path).map_err(|e|e.to_string())?;if !m.is_file()||m.len()>50*1024*1024{return Err(tr("Файл слишком большой или недоступен","File is too large or unavailable").into())}
 let p=profile();fs::create_dir_all(&p).map_err(|e|e.to_string())?;let tmp=p.join("wallpaper.tmp.png");
 let source=CString::new(path.as_os_str().as_bytes()).map_err(|_|"Invalid filename")?;let target=CString::new(tmp.as_os_str().as_bytes()).map_err(|_|"Invalid filename")?;
 let mut error=null_mut();let pix=gdk_pixbuf_new_from_file_at_scale(source.as_ptr(),2560,1440,1,&mut error);
 if !error.is_null(){g_error_free(error)}if pix.is_null(){return Err(tr("Не удалось открыть картинку","Cannot open image").into())}
 error=null_mut();let ok=gdk_pixbuf_savev(pix,target.as_ptr(),c"png".as_ptr(),null_mut(),null_mut(),&mut error);g_object_unref(pix);if !error.is_null(){g_error_free(error)}
 if ok==0{return Err(tr("Не удалось сохранить обои","Cannot save wallpaper").into())}
 fs::rename(tmp,p.join("wallpaper.png")).map_err(|e|e.to_string())
}
unsafe extern "C" fn open_dialog(widget:P,_:P){
 let t=THEME.with(|x|x.borrow().clone());
 let dialog=gtk_dialog_new();gtk_widget_set_name(dialog,c"rusty-theme-dialog".as_ptr());
 gtk_window_set_title(dialog,c(tr("Тема оформления Rusty","Rusty appearance")).as_ptr());let parent=gtk_widget_get_toplevel(widget);
 if is_a(parent,gtk_window_get_type()){gtk_window_set_transient_for(dialog,parent);}
 gtk_window_set_modal(dialog,1);gtk_window_set_default_size(dialog,450,320);gtk_window_set_resizable(dialog,1);
 let area=gtk_dialog_get_content_area(dialog);let box_=gtk_box_new(1,12);
 gtk_widget_set_margin_start(box_,18);gtk_widget_set_margin_end(box_,18);gtk_widget_set_margin_top(box_,16);gtk_widget_set_margin_bottom(box_,12);
 gtk_box_pack_start(area,box_,1,1,0);
 add_label(box_,tr("Цвет темы","Theme accent"));
 let row=gtk_box_new(0,8);let current=rgba(&t.accent);let color=gtk_color_button_new_with_rgba(&current);gtk_widget_set_size_request(color,80,40);
 let entry=gtk_entry_new();gtk_entry_set_width_chars(entry,10);gtk_entry_set_max_length(entry,7);gtk_entry_set_text(entry,c(&t.accent).as_ptr());atk_object_set_name(gtk_widget_get_accessible(entry),c(tr("Код цвета","Accent hex")).as_ptr());
 gtk_box_pack_start(row,color,0,0,0);gtk_box_pack_start(row,entry,1,1,0);gtk_box_pack_start(box_,row,0,1,0);
 g_signal_connect_data(color,c"color-set".as_ptr(),color_set as *const () as P,entry,null_mut(),0);
 g_signal_connect_data(entry,c"changed".as_ptr(),hex_changed as *const () as P,color,null_mut(),0);
 add_label(box_,tr("Обои главной страницы","New-tab wallpaper"));
 let pick=gtk_file_chooser_button_new(c(tr("Выбрать картинку","Choose image")).as_ptr(),0);gtk_file_chooser_button_set_width_chars(pick,24);atk_object_set_name(gtk_widget_get_accessible(pick),c(tr("Выбрать обои","Choose wallpaper")).as_ptr());
 let filter=gtk_file_filter_new();gtk_file_filter_set_name(filter,c(tr("Изображения","Images")).as_ptr());gtk_file_filter_add_pixbuf_formats(filter);gtk_file_chooser_add_filter(pick,filter);
 if t.wallpaper{if let Ok(path)=CString::new(profile().join("wallpaper.png").as_os_str().as_bytes()){gtk_file_chooser_set_filename(pick,path.as_ptr());}}
 gtk_box_pack_start(box_,pick,0,1,0);
 let standard=gtk_check_button_new_with_label(c(tr("Использовать стандартный пейзаж","Use default landscape")).as_ptr());gtk_toggle_button_set_active(standard,(!t.wallpaper) as c_int);gtk_box_pack_start(box_,standard,0,1,0);
 g_signal_connect_data(pick,c"file-set".as_ptr(),file_set as *const () as P,standard,null_mut(),0);
 let status=gtk_label_new(c(tr("Картинка сохранится только в локальном профиле Rusty.","Image is stored only in your local Rusty profile.")).as_ptr());gtk_label_set_xalign(status,0.);gtk_label_set_line_wrap(status,1);gtk_box_pack_start(box_,status,0,1,0);
 gtk_dialog_add_button(dialog,c(tr("Сбросить","Reset")).as_ptr(),1);let btn=gtk_dialog_add_button(dialog,c(tr("Применить","Apply")).as_ptr(),2);gtk_widget_set_name(btn,c"rusty-theme-apply".as_ptr());gtk_dialog_add_button(dialog,c(tr("Закрыть","Close")).as_ptr(),-7);
 gtk_widget_show_all(dialog);
 loop{match gtk_dialog_run(dialog){
 1=>{let reset=Theme::default();if save(&reset).is_ok(){apply(&reset);scan(null_mut());break}else{gtk_label_set_text(status,c(tr("Не удалось сохранить настройки","Cannot save settings")).as_ptr())}},
 2=>{
   let accent=text(gtk_entry_get_text(entry)).trim().to_lowercase();
   if !valid_color(&accent){gtk_label_set_text(status,c(tr("Введите цвет в формате #RRGGBB","Enter a color as #RRGGBB")).as_ptr());continue}
   let mut custom=gtk_toggle_button_get_active(standard)==0;
   let file=gtk_file_chooser_get_filename(pick);
   let path=if file.is_null(){None}else{let bytes=CStr::from_ptr(file).to_bytes().to_vec();g_free(file.cast());Some(PathBuf::from(std::ffi::OsStr::from_bytes(&bytes)))};
   if custom{if let Some(path)=path{if path!=profile().join("wallpaper.png"){if let Err(e)=normalize_image(&path){gtk_label_set_text(status,c(&e).as_ptr());continue}}}else if !profile().join("wallpaper.png").is_file(){custom=false;}}
   let next=Theme{accent,wallpaper:custom};
   if save(&next).is_err(){gtk_label_set_text(status,c(tr("Не удалось сохранить настройки","Cannot save settings")).as_ptr());continue}
   apply(&next);scan(null_mut());break;
 },
 _=>break}}
 gtk_widget_destroy(dialog);
}
#[no_mangle]pub unsafe extern "C" fn gtk_module_init(_argc:*mut c_int,_argv:*mut *mut *mut c_char){
 // Only the Rusty AppRun opts in. Do not persist a GTK_MODULES change system-wide or in children.
 let is_rusty=std::env::current_exe().ok().and_then(|p|p.file_name().map(|n|n=="rusty")).unwrap_or(false);
 if !is_rusty||std::env::var("RUSTY_APPEARANCE_MODULE").as_deref()!=Ok("1"){return}
 let original=std::env::var_os("RUSTY_PREVIOUS_GTK_MODULES").unwrap_or_default();
 if original.is_empty(){std::env::remove_var("GTK_MODULES")}else{std::env::set_var("GTK_MODULES",original)}
 std::env::remove_var("RUSTY_APPEARANCE_MODULE");std::env::remove_var("RUSTY_PREVIOUS_GTK_MODULES");
 g_idle_add(initial,null_mut());g_timeout_add(700,scan,null_mut());
}
unsafe extern "C" fn initial(_:P)->c_int{scan(null_mut());0}
#[cfg(test)]mod tests{use super::*;#[test]fn validate(){assert!(valid_color("#42A5F5"));assert!(!valid_color("url(evil)"));assert!(!valid_color("#fff"));assert_eq!(contrast("#ffffff"),"#181922");assert_eq!(contrast("#001100"),"#ffffff");assert!(css(&Theme{accent:"#42a5f5".into(),wallpaper:false}).contains("#42a5f5"));assert_eq!(file_uri(Path::new("/a b/ж.png")),"file:///a%20b/%D0%B6.png");}}
