#![cfg_attr(not(debug_assertions), windows_subsystem="windows")]
use serde::{Deserialize,Serialize};
mod vault_ui;
use zeroize::Zeroize;
use std::{cell::RefCell,collections::HashMap,env,fs,io::Read,path::{Path,PathBuf},process::Command,sync::{Arc,atomic::{AtomicBool,AtomicU64,Ordering}},time::{Duration,Instant}};
use sha2::{Sha256,Digest};
use tao::{dpi::{LogicalPosition,LogicalSize},event::{Event,WindowEvent},event_loop::{ControlFlow,EventLoopBuilder,EventLoopProxy},window::{Fullscreen,Icon,Window,WindowBuilder},platform::windows::WindowBuilderExtWindows};
use wry::{WebView,WebViewBuilder,WebViewExtWindows,WebViewBuilderExtWindows,WebContext,Rect,NewWindowResponse,PageLoadEvent,ProxyConfig,ProxyEndpoint};
use webview2_com::{ContainsFullScreenElementChangedEventHandler,DownloadStartingEventHandler,AcceleratorKeyPressedEventHandler,Microsoft::Web::WebView2::Win32::*};
use windows::{core::{Interface,HSTRING,PWSTR},Win32::{System::Com::CoTaskMemFree,UI::{WindowsAndMessaging::{MessageBoxW,MB_OK,MB_ICONERROR},Input::KeyboardAndMouse::GetKeyState}}};
const VERSION:&str=env!("CARGO_PKG_VERSION");
const ROOT:&str="https://github.com/Gamekompanet/Rusty/releases/download/windows-latest/";
static IDS:AtomicU64=AtomicU64::new(1);
thread_local!{static OPS:RefCell<HashMap<u64,ICoreWebView2DownloadOperation>>=RefCell::new(HashMap::new());}
#[derive(Clone,Deserialize,Serialize)]#[serde(default,rename_all="camelCase")]
struct Settings{lang:String,bookmarks:Vec<String>,quick:Vec<[String;2]>,auto_update:bool,proxy:String,accent:String,wallpaper:bool}
impl Default for Settings{fn default()->Self{Self{lang:"ru".into(),bookmarks:vec![],quick:default_quick(),auto_update:true,proxy:String::new(),accent:"#ff935e".into(),wallpaper:false}}}
fn default_quick()->Vec<[String;2]>{[["▶","https://www.youtube.com/"],["</>","https://github.com/"],["◇","https://modrinth.com/"],["△","https://wiki.archlinux.org/"]].map(|x|[x[0].into(),x[1].into()]).to_vec()}
#[derive(Clone,Serialize)]struct TabInfo{id:u64,title:String,url:String,loading:bool,back:bool,forward:bool}
struct Tab{info:TabInfo,view:Option<WebView>,zoom:f64}
#[derive(Clone,Serialize)]struct Transfer{id:u64,name:String,path:PathBuf,bytes:i64,total:i64,status:String}
#[derive(Debug,Clone)]struct Update{version:String,hash:String}
#[derive(Deserialize)]struct UiCommand{cmd:String,value:String}
enum Msg{PageFullscreen(u64,bool),Escape,Ui(String),Navigate(u64,String,bool),Title(u64,String),New(String),Download(Transfer),Update(Result<Option<Update>,String>),Staged(Result<(PathBuf,PathBuf,String),String>)}
struct App{manual_full:bool,video_full:Option<u64>,window:Window,chrome:WebView,context:WebContext,_ui_context:WebContext,tabs:Vec<Tab>,active:u64,settings:Settings,dir:PathBuf,panel:String,transfers:Vec<Transfer>,proxy:EventLoopProxy<Msg>,update:Option<Update>,update_status:String,checking:bool,last_check:Instant,smoke:bool,first_ready:bool,vault:Option<rusty_vault::Vault>,vault_activity:Instant,vault_smoke:bool,chrome_ready:Arc<AtomicBool>,vault_privacy:bool}
fn uid()->u64{IDS.fetch_add(1,Ordering::Relaxed)}
fn target(s:&str)->String{let s=s.trim();let lo=s.to_lowercase();if s.is_empty(){return "".into()}if !s.chars().any(char::is_whitespace){if lo.starts_with("https://")||lo.starts_with("http://"){return s.into()}let host=s.split(['/', '?','#']).next().unwrap_or("");if !host.contains('@')&&!s.contains("://")&&(host.contains('.')||host.split(':').next()==Some("localhost")||host.starts_with('[')){return format!("https://{s}")}}let mut q=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric(){q.push(b as char)}else{q.push_str(&format!("%{b:02X}"))}}format!("https://duckduckgo.com/?q={q}")}
fn safe_web(u:&str)->bool{u.starts_with("http://")||u.starts_with("https://")}
fn home_dir()->PathBuf{env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(env::temp_dir)}
fn app_dir()->PathBuf{env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(home_dir).join("rusty")}
fn load_settings(dir:&Path)->Settings{let mut s:Settings=fs::read(dir.join("settings.json")).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default();s.bookmarks.retain(|b|safe_web(b));s.quick.retain(|q|q.len()==2&&safe_web(&q[1]));for url in std::mem::take(&mut s.bookmarks){
    if !s.quick.iter().any(|q|q[1]==url){s.quick.push([String::new(),url]);}
}if !valid_accent(&s.accent){s.accent="#ff935e".into()}s.wallpaper&=dir.join("wallpaper.data").is_file();s}
fn valid_accent(s:&str)->bool{s.len()==7&&s.starts_with('#')&&s.as_bytes()[1..].iter().all(|b|b.is_ascii_hexdigit())}
fn valid_wallpaper(s:&str)->bool{let Some(data)=s.strip_prefix("data:image/jpeg;base64,")else{return false};!data.is_empty()&&data.len()<=8*1024*1024&&data.len()%4==0&&data.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'+'|b'/'|b'='))&&data.starts_with("/9j/")}
fn save_wallpaper(dir:&Path,data:&str)->Result<(),String>{if !valid_wallpaper(data){return Err("Invalid or oversized wallpaper".into())}fs::create_dir_all(dir).map_err(|e|e.to_string())?;let tmp=dir.join("wallpaper.data.tmp");fs::write(&tmp,data).map_err(|e|e.to_string())?;fs::rename(tmp,dir.join("wallpaper.data")).map_err(|e|e.to_string())}
fn read_wallpaper(dir:&Path)->Option<String>{let p=dir.join("wallpaper.data");if fs::metadata(&p).ok()?.len()>9*1024*1024{return None}let d=fs::read_to_string(p).ok()?;valid_wallpaper(&d).then_some(d)}
fn save_settings(dir:&Path,s:&Settings){if let Ok(bytes)=serde_json::to_vec_pretty(s){let _=fs::write(dir.join("settings.json"),bytes);}}
fn rect(x:u32,y:u32,w:u32,h:u32)->Rect{Rect{position:LogicalPosition::new(x,y).into(),size:LogicalSize::new(w.max(1),h.max(1)).into()}}
fn unique_path(base:&Path,original:&Path)->PathBuf{let name=original.file_name().unwrap_or_else(||std::ffi::OsStr::new("download"));let mut p=base.join(name);let stem=original.file_stem().unwrap_or(name).to_string_lossy();let ext=original.extension().map(|x|format!(".{}",x.to_string_lossy())).unwrap_or_default();let mut i=1;while p.exists()||OPS.with(|ops|ops.borrow().values().any(|op|unsafe{let mut v=PWSTR::null();if op.ResultFilePath(&mut v).is_ok(){pw(v)==p.to_string_lossy()}else{false}})){p=base.join(format!("{stem} ({i}){ext}"));i+=1;}p}
unsafe fn pw(p:PWSTR)->String{if p.is_null(){return String::new()}let s=p.to_string().unwrap_or_default();CoTaskMemFree(Some(p.0.cast()));s}
fn download_hooks(view:&WebView,proxy:EventLoopProxy<Msg>)->windows::core::Result<()>{
    unsafe{let w:ICoreWebView2_4=view.webview().cast()?;w.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(move|_,args|{
        let Some(args)=args else{return Ok(())};
        let op=args.DownloadOperation()?;let mut v=PWSTR::null();args.ResultFilePath(&mut v)?;let original=PathBuf::from(pw(v));
        let base=home_dir().join("Downloads");if fs::create_dir_all(&base).is_err(){args.SetCancel(true)?;return Ok(())}
        let p=unique_path(&base,&original);let id=uid();let name=p.file_name().unwrap_or_default().to_string_lossy().to_string();
        args.SetResultFilePath(&HSTRING::from(p.as_path()))?;args.SetHandled(true)?;
        OPS.with(|ops|ops.borrow_mut().insert(id,op));let _=proxy.send_event(Msg::Download(Transfer{id,name,path:p,bytes:0,total:0,status:"active".into()}));Ok(())
    })),&mut Default::default())?;}Ok(())
}
fn watch_fullscreen(view:&WebView,id:u64,proxy:EventLoopProxy<Msg>)->windows::core::Result<()>{
    unsafe {
        view.webview().add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender,_|{
                if let Some(web)=sender {
                    let mut full=windows::core::BOOL(0);
                    web.ContainsFullScreenElement(&mut full)?;
                    let _=proxy.send_event(Msg::PageFullscreen(id,full.as_bool()));
                }
                Ok(())
            })), &mut Default::default())?;
    }
    Ok(())
}
fn keyboard_hooks(view:&WebView,proxy:EventLoopProxy<Msg>)->windows::core::Result<()>{
    unsafe{view.controller().add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move|_,args|{
        let Some(args)=args else{return Ok(())};let mut kind=COREWEBVIEW2_KEY_EVENT_KIND::default();args.KeyEventKind(&mut kind)?;
        if kind!=COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN&&kind!=COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN{return Ok(())}
        let mut key=0;args.VirtualKey(&mut key)?;let ctrl=GetKeyState(0x11)<0;let alt=GetKeyState(0x12)<0;
        if key==0x1b {let _=proxy.send_event(Msg::Escape);return Ok(())}
        let cmd=if key==0x7a{"fullscreen"}else if ctrl{match key{0x44=>"bookmark_current",0x54=>"new",0x57=>"close_current",0x4c=>"address",0x4a=>"downloads",0xbc=>"settings",0x52=>"reload",0xbb|0x6b=>"zoom_in",0xbd|0x6d=>"zoom_out",0x30=>"zoom_reset",_=>""}}else if alt{match key{0x25=>"back",0x27=>"forward",0x24=>"home",_=>""}}else if key==0x74{"reload"}else{""};
        if !cmd.is_empty(){args.SetHandled(true)?;let _=proxy.send_event(Msg::Ui(serde_json::json!({"cmd":cmd,"value":""}).to_string()));}Ok(())
    })),&mut Default::default())?;}Ok(())
}
fn version_tuple(s:&str)->Option<(u32,u32,u32)>{let mut a=s.split('.');let v=(a.next()?.parse().ok()?,a.next()?.parse().ok()?,a.next()?.parse().ok()?);if a.next().is_some(){None}else{Some(v)}}
fn digest(p:&Path)->Result<String,String>{let mut f=fs::File::open(p).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut buf=[0;65536];loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}h.update(&buf[..n]);}Ok(format!("{:x}",h.finalize()))}
fn curl(u:&str,output:Option<&Path>)->Result<Vec<u8>,String>{let mut c=Command::new("curl.exe");c.args(["-q","--fail","--location","--max-redirs","5","--proto","=https","--proto-redir","=https","--connect-timeout","10","--max-time","120","--max-filesize",if output.is_some(){"100000000"}else{"16384"},"--silent","--show-error"]);if let Some(p)=output{c.arg("--output").arg(p);}c.arg(u);use std::os::windows::process::CommandExt;c.creation_flags(0x08000000);let o=c.output().map_err(|e|e.to_string())?;if o.status.success(){Ok(o.stdout)}else{Err(String::from_utf8_lossy(&o.stderr).trim().to_string())}}
fn parse_manifest(s:&str)->Result<Option<Update>,String>{let mut p=s.split_whitespace();let v=p.next().ok_or("Manifest missing version")?;let h=p.next().ok_or("Manifest missing SHA-256")?;if p.next().is_some()||h.len()!=64||!h.bytes().all(|b|b.is_ascii_hexdigit()) {return Err("Invalid manifest".into())}let vt=version_tuple(v).ok_or("Invalid version")?;if vt<=version_tuple(VERSION).unwrap(){return Ok(None)}Ok(Some(Update{version:v.into(),hash:h.to_lowercase()}))}
fn check_update()->Result<Option<Update>,String>{let data=curl(&format!("{ROOT}latest-windows.txt"),None)?;parse_manifest(std::str::from_utf8(&data).map_err(|e|e.to_string())?)}
fn stage_update(u:Update)->Result<(PathBuf,PathBuf,String),String>{let target=env::current_exe().map_err(|e|e.to_string())?;let dir=target.parent().ok_or("No executable directory")?;let staged=dir.join(format!(".rusty-{}-{}.pending.exe",u.version,std::process::id()));let worker=env::temp_dir().join(format!("rusty-update-{}.exe",std::process::id()));let r=(||{curl(&format!("{ROOT}rusty-{}-windows-x86_64.exe",u.version),Some(&staged))?;if digest(&staged)?!=u.hash{return Err("SHA-256 mismatch".into())}let mut m=[0;2];fs::File::open(&staged).map_err(|e|e.to_string())?.read_exact(&mut m).map_err(|e|e.to_string())?;if &m!=b"MZ"{return Err("Not a Windows executable".into())}fs::copy(&target,&worker).map_err(|e|e.to_string())?;Ok((staged.clone(),worker.clone(),u.hash.clone()))})();if r.is_err(){let _=fs::remove_file(staged);let _=fs::remove_file(worker);}r}
fn apply_update(args:&[String])->Result<(),String>{if args.len()!=5{return Err("Invalid update arguments".into())}let target=PathBuf::from(&args[2]);let staged=PathBuf::from(&args[3]);if target.parent()!=staged.parent()||!staged.file_name().unwrap_or_default().to_string_lossy().starts_with(".rusty-")||digest(&staged)?!=args[4]{return Err("Invalid update file".into())}let backup=target.with_extension("exe.rusty-old");if backup.exists(){fs::remove_file(&backup).map_err(|e|e.to_string())?;}for _ in 0..100{if fs::rename(&target,&backup).is_ok(){match fs::rename(&staged,&target){Ok(())=>{
  // The old instance has released the executable. Launch the new version before
  // deleting the rollback copy; if CreateProcess fails restore the old binary.
  let dir=target.parent().ok_or("No executable directory")?;
  match Command::new(&target).current_dir(dir).spawn(){
    Ok(_)=>{let _=fs::remove_file(&backup);return Ok(())},
    Err(e)=>{let _=fs::rename(&target,&staged);let _=fs::rename(&backup,&target);return Err(format!("New version could not start: {e}"))}
  }
},Err(e)=>{let _=fs::rename(&backup,&target);return Err(e.to_string())}}}std::thread::sleep(Duration::from_millis(200));}Err("Close all Rusty windows and retry".into())}
impl App{
fn appearance(&self){let image=if self.settings.wallpaper{read_wallpaper(&self.dir)}else{None};let data=serde_json::json!({"accent":self.settings.accent,"wallpaper":image});let _=self.chrome.evaluate_script(&format!("if(window.applyTheme)window.applyTheme({data})"));}
fn appearance_commit(&mut self){save_settings(&self.dir,&self.settings);self.appearance();self.sync();}
fn index(&self,id:u64)->Option<usize>{self.tabs.iter().position(|t|t.info.id==id)}
fn active_index(&self)->usize{self.index(self.active).unwrap_or(0)}
fn size(&self)->(u32,u32){let s=self.window.inner_size().to_logical::<u32>(self.window.scale_factor());(s.width,s.height)}
fn full(&self)->bool { self.manual_full || self.video_full==Some(self.active) }
fn apply_full(&self){
    let target=self.full();
    if self.window.fullscreen().is_some()!=target {
        self.window.set_fullscreen(target.then_some(Fullscreen::Borderless(None)));
    }
    self.layout();
    if target {
        if let Some(v)=&self.tabs[self.active_index()].view {let _=v.focus();}
    }
}
fn restore(&mut self){
    if self.full(){
        if self.video_full.take().is_some(){
            if let Some(v)=&self.tabs[self.active_index()].view {
                let _=v.evaluate_script("if(document.fullscreenElement)document.exitFullscreen().catch(()=>{})");
            }
        }
        self.manual_full=false;
        self.apply_full();
    }
}
fn toggle_full(&mut self){
    if self.full(){ self.restore();return }
    if self.tabs[self.active_index()].view.is_none()||self.panel=="vault"{return}
    self.panel.clear();
    self.manual_full=true;
    self.sync();
    self.apply_full();
}
fn page_bounds(&self)->Rect{let(w,h)=self.size();if self.full(){return rect(0,0,w,h)}rect(0,92,w.saturating_sub(if self.panel.is_empty(){0}else if self.panel=="vault"{416}else{366}),h.saturating_sub(92))}
fn layout(&self){let(w,h)=self.size();let _=self.chrome.set_visible(!self.full());let _=self.chrome.set_bounds(rect(0,0,w,h));for t in &self.tabs{if let Some(v)=&t.view{let _=v.set_bounds(self.page_bounds());let _=v.set_visible(t.info.id==self.active&&!t.info.url.is_empty()&&self.panel!="vault");}}}
fn sync(&mut self){if self.panel!="vault"{self.vault=None;}for t in &mut self.tabs{if let Some(v)=&t.view{unsafe{let mut b=windows::core::BOOL(0);if v.webview().CanGoBack(&mut b).is_ok(){t.info.back=b.as_bool()}if v.webview().CanGoForward(&mut b).is_ok(){t.info.forward=b.as_bool()}}}}let data=serde_json::json!({"tabs":self.tabs.iter().map(|x|&x.info).collect::<Vec<_>>(),"active":self.active,"lang":self.settings.lang,"bookmarks":self.settings.bookmarks,"quick":self.settings.quick,"panel":self.panel,"transfers":self.transfers,"proxy":self.settings.proxy,"accent":self.settings.accent,"wallpaper":self.settings.wallpaper,"version":VERSION,"autoUpdate":self.settings.auto_update,"updateStatus":self.update_status,"updateReady":self.update.is_some()});let _=self.chrome.evaluate_script(&format!("if(window.setState)window.setState({data})"));let title=&self.tabs[self.active_index()].info.title;self.window.set_title(&format!("{} — rusty",if title.is_empty(){"rusty"}else{title}));}
fn new_tab(&mut self,u:&str){self.restore();if self.panel=="vault"{self.panel.clear();self.vault=None;}let id=uid();self.tabs.push(Tab{info:TabInfo{id,title:String::new(),url:String::new(),loading:false,back:false,forward:false},view:None,zoom:1.0});self.active=id;if !u.is_empty(){self.go(u);}self.layout();self.sync();}
fn build_tab(&mut self,i:usize,u:&str)->Result<(),String>{let id=self.tabs[i].info.id;let p=self.proxy.clone();let p2=p.clone();let p3=p.clone();let bounds=self.page_bounds();let mut b=WebViewBuilder::new_with_web_context(&mut self.context).with_bounds(bounds).with_url(u).with_hotkeys_zoom(true).with_navigation_handler(|u|safe_web(&u)||u=="about:blank").with_new_window_req_handler(move|u,_|{if safe_web(&u){let _=p.send_event(Msg::New(u));}NewWindowResponse::Deny}).with_document_title_changed_handler(move|t|{let _=p2.send_event(Msg::Title(id,t));}).with_on_page_load_handler(move|state,u|{let _=p3.send_event(Msg::Navigate(id,u,matches!(state,PageLoadEvent::Started)));});
if let Some((host,port))=parse_proxy(&self.settings.proxy){b=b.with_proxy_config(ProxyConfig::Http(ProxyEndpoint{host,port}));}
let v=b.build_as_child(&self.window).map_err(|e|e.to_string())?;download_hooks(&v,self.proxy.clone()).map_err(|e|e.to_string())?;let _=keyboard_hooks(&v,self.proxy.clone());watch_fullscreen(&v,id,self.proxy.clone()).map_err(|e|e.to_string())?;self.tabs[i].view=Some(v);Ok(())}
fn go(&mut self,u:&str){self.restore();if self.panel=="vault"{self.panel.clear();self.vault=None;}let u=target(u);let i=self.active_index();if u.is_empty(){self.home();return}if !safe_web(&u){return}self.tabs[i].info.url=u.clone();self.tabs[i].info.title=u.clone();self.tabs[i].info.loading=true;
let result=if let Some(v)=&self.tabs[i].view{v.load_url(&u).map_err(|e|e.to_string())}else{self.build_tab(i,&u)};
if let Err(e)=result{self.tabs[i].info.title=format!("Ошибка: {e}");self.tabs[i].info.url.clear();self.tabs[i].info.loading=false;self.update_status=e;self.panel="settings".into();}
self.layout();self.sync();}
fn home(&mut self){self.restore();if self.panel=="vault"{self.panel.clear();self.vault=None;}let i=self.active_index();self.tabs[i].view=None;self.tabs[i].info.url.clear();self.tabs[i].info.title.clear();self.tabs[i].info.loading=false;self.tabs[i].info.back=false;self.tabs[i].info.forward=false;self.layout();self.sync();}
fn close(&mut self,id:u64){self.restore();if self.panel=="vault"{self.panel.clear();self.vault=None;}if let Some(i)=self.index(id){self.tabs.remove(i);if self.tabs.is_empty(){self.new_tab("");return}if self.active==id{self.active=self.tabs[i.min(self.tabs.len()-1)].info.id}}self.layout();self.sync();}
fn panel(&mut self,name:&str){self.restore();self.panel=if self.panel==name||name.is_empty(){String::new()}else{name.into()};self.layout();self.sync();}
fn begin_check(&mut self){if self.checking{return}self.checking=true;self.last_check=Instant::now();self.update_status="Checking GitHub…".into();self.sync();let p=self.proxy.clone();std::thread::spawn(move||{let _=p.send_event(Msg::Update(check_update()));});}
fn tick(&mut self){if self.vault.is_some() && self.vault_activity.elapsed()>=Duration::from_secs(300){self.vault=None;self.vault_status();}let mut changed=false;for d in &mut self.transfers{if d.status!="active"{continue}OPS.with(|ops|{let mut ops=ops.borrow_mut();if let Some(op)=ops.get(&d.id){unsafe{let mut bytes=0;let mut total=0;let mut state=COREWEBVIEW2_DOWNLOAD_STATE::default();let _=op.BytesReceived(&mut bytes);let _=op.TotalBytesToReceive(&mut total);let _=op.State(&mut state);if d.bytes!=bytes||d.total!=total{d.bytes=bytes;d.total=total;changed=true;}if state!=COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS{d.status=if state==COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED{"done".into()}else{"failed".into()};ops.remove(&d.id);changed=true;}}}})}if changed{self.sync()}if self.settings.auto_update&&self.last_check.elapsed()>=Duration::from_secs(21600){self.begin_check();}}
fn ui(&mut self,mut raw:String,flow:&mut ControlFlow){let Ok(c)=serde_json::from_str::<UiCommand>(&raw)else{return};raw.zeroize();if c.cmd=="vault_smoke_failed"&&self.vault_smoke{let _=fs::write(self.dir.join("startup-error.txt"),&c.value);std::process::exit(3)}if c.cmd=="vault_smoke_done"&&self.vault_smoke{if self.vault.is_none(){let check=rusty_vault::Vault::open(&self.dir,"Test only master passphrase 482");if let Ok(v)=check{if v.records().len()==1&&v.records()[0].password=="fixture-only-secret"&&v.records()[0].email=="fixture@example.test"{std::process::exit(0)}}}std::process::exit(2)}if c.cmd.starts_with("vault_"){self.vault_command(&c.cmd,c.value);return}let i=self.active_index();let id=c.value.parse::<u64>().unwrap_or(0);match c.cmd.as_str(){
"ready"=>{if self.smoke||self.vault_smoke{let _=fs::write(self.dir.join("startup-error.txt"),format!("Chrome ready; vault privacy available: {}",self.vault_privacy));}self.chrome_ready.store(true,Ordering::Release);self.appearance();self.sync();if !self.first_ready{self.first_ready=true;if self.vault_smoke{let _=self.chrome.evaluate_script(include_str!("vault_smoke.js"));}else if self.smoke{self.new_tab("http://127.0.0.1:18765/smoke.html");}else if self.settings.auto_update{self.begin_check();}}},
"fullscreen"=>self.toggle_full(),"new"=>self.new_tab(""),"go"=>self.go(&c.value),"home"=>self.home(),"close"=>self.close(id),"close_current"=>self.close(self.active),"select"=>{self.restore();if self.index(id).is_some(){self.active=id;self.layout();self.sync();}},
"reorder"=>{if let Some((a,b))=c.value.split_once(':'){if let (Some(x),Some(y))=(a.parse().ok().and_then(|id|self.index(id)),b.parse().ok().and_then(|id|self.index(id))){let t=self.tabs.remove(x);self.tabs.insert(y.min(self.tabs.len()),t);self.sync();}}},
"address"=>{self.restore();let _=self.chrome.focus();let _=self.chrome.evaluate_script("window.focusAddress()");},
"back"|"forward"|"reload"=>{if let Some(v)=&self.tabs[i].view{unsafe{let w=v.webview();let _=match c.cmd.as_str(){"back"=>w.GoBack(),"forward"=>w.GoForward(),_ if self.tabs[i].info.loading=>w.Stop(),_=>w.Reload()};}}},
 "bookmark_current"=>{self.restore();let _=self.chrome.focus();let _=self.chrome.evaluate_script("document.getElementById('star').click()");},
 "bookmark_save"|"bookmark_remove"=>{
    if let Ok([old,name,url])=serde_json::from_str::<[String;3]>(&c.value){
        let links=&mut self.settings.quick;
        if c.cmd=="bookmark_remove" {
            links.retain(|q|q[1]!=old);
        } else {
            if !safe_web(&url)||url.chars().any(|x|x.is_control()||x.is_whitespace())||name.trim().is_empty(){return}
            if links.iter().any(|q|q[1]==url&&q[1]!=old){return}
            let item=[name,url];
            if old.is_empty(){links.push(item)}
            else if let Some(q)=links.iter_mut().find(|q|q[1]==old){*q=item}
            else{return}
        }
        save_settings(&self.dir,&self.settings);
        self.panel("");
    }
 },
"zoom_in"|"zoom_out"|"zoom_reset"=>{let t=&mut self.tabs[i];t.zoom=match c.cmd.as_str(){"zoom_in"=>(t.zoom+0.1).min(3.0),"zoom_out"=>(t.zoom-0.1).max(0.3),_=>1.0};if let Some(v)=&t.view{let _=v.zoom(t.zoom);}},
"downloads"|"settings"=>self.panel(&c.cmd),"panel" if matches!(c.value.as_str(),""|"settings"|"downloads"|"theme"|"vault"|"bookmark")=>self.panel(&c.value),
"language" if matches!(c.value.as_str(),"ru"|"en")=>{self.settings.lang=c.value;save_settings(&self.dir,&self.settings);self.sync()},
"proxy"=>{if c.value.is_empty()||parse_proxy(&c.value).is_some(){self.settings.proxy=c.value;save_settings(&self.dir,&self.settings);self.update_status="Proxy saved. Restart rusty.".into();}else{self.update_status="Use 127.0.0.1:PORT (local HTTP proxy).".into();}self.sync()},
"theme_color" if valid_accent(&c.value)=>{self.settings.accent=c.value.to_lowercase();self.appearance_commit();},
"theme_wallpaper"=>{match save_wallpaper(&self.dir,&c.value){Ok(())=>{self.settings.wallpaper=true;self.appearance_commit();},Err(e)=>{let _=self.chrome.evaluate_script(&format!("if(window.themeError)window.themeError({})",serde_json::to_string(&e).unwrap_or_default()));}}},
"theme_wallpaper_reset"=>{self.settings.wallpaper=false;self.appearance_commit();},
"theme_reset"=>{self.settings.accent="#ff935e".into();self.settings.wallpaper=false;self.appearance_commit();},
"auto"=>{self.settings.auto_update=c.value=="true";save_settings(&self.dir,&self.settings);self.sync()},"check"=>self.begin_check(),
"install"=>{if let Some(u)=self.update.clone(){self.update=None;self.update_status="Downloading and checking SHA-256…".into();self.sync();let p=self.proxy.clone();std::thread::spawn(move||{let _=p.send_event(Msg::Staged(stage_update(u)));});}},
"cancel"=>{OPS.with(|ops|if let Some(op)=ops.borrow().get(&id){unsafe{let _=op.Cancel();}});},
"open"|"folder"=>{if let Some(d)=self.transfers.iter().find(|d|d.id==id&&d.status=="done"){if c.cmd=="folder"{let _=Command::new("explorer.exe").arg(format!("/select,{}",d.path.display())).spawn();}else if d.path.is_file(){let _=Command::new("explorer.exe").arg(&d.path).spawn();}}},
_=>{}
}let _=flow;}
}
fn parse_proxy(s:&str)->Option<(String,String)>{let (host,port)=s.split_once(':')?;if !matches!(host,"127.0.0.1"|"localhost")||port.parse::<u16>().ok()?==0{return None}Some((host.into(),port.into()))}
fn report(e:&str){unsafe{let _=MessageBoxW(None,&HSTRING::from(e),&HSTRING::from("rusty"),MB_OK|MB_ICONERROR);}}
fn app(smoke:bool,vault_smoke:bool)->Result<(),String>{let dir=if smoke||vault_smoke{env::temp_dir().join(format!("rusty-smoke-{}",std::process::id()))}else{app_dir()};fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let settings=load_settings(&dir);let event_loop=EventLoopBuilder::<Msg>::with_user_event().build();let proxy=event_loop.create_proxy();let icon=Icon::from_rgba(include_bytes!("../assets/rusty.rgba").to_vec(),64,64).map_err(|e|e.to_string())?;let window=WindowBuilder::new().with_title("rusty").with_window_icon(Some(icon.clone())).with_taskbar_icon(Some(icon)).with_inner_size(LogicalSize::new(1180.0,760.0)).with_min_inner_size(LogicalSize::new(620.0,400.0)).build(&event_loop).map_err(|e|e.to_string())?;
let s=window.inner_size().to_logical::<u32>(window.scale_factor());let mut ui_context=WebContext::new(Some(dir.join("ui")));let context=WebContext::new(Some(dir.join("webview")));let p=proxy.clone();let chrome_ready=Arc::new(AtomicBool::new(false));let navigation_ready=chrome_ready.clone();
let chrome=WebViewBuilder::new_with_web_context(&mut ui_context).with_bounds(rect(0,0,s.width,s.height)).with_html(include_str!("ui.html")).with_navigation_handler(move|u|!navigation_ready.load(Ordering::Acquire)&&(u=="about:blank"||u.starts_with("data:text/html"))).with_new_window_req_handler(|_,_|NewWindowResponse::Deny).with_ipc_handler(move|r|{let _=p.send_event(Msg::Ui(r.into_body()));}).with_browser_accelerator_keys(false).build_as_child(&window).map_err(|e|format!("WebView2: {e}. Install Microsoft Edge WebView2 Runtime."))?;
// Do not make the entire browser unusable on an old WebView2 runtime.
 // Vault access fails closed unless the private chrome can disable autofill and devtools.
let chrome_ref=&chrome;let vault_privacy=unsafe{(move || -> windows::core::Result<()>{
 let settings=chrome_ref.webview().Settings()?;
 settings.SetAreDevToolsEnabled(false)?;
 let privacy:ICoreWebView2Settings4=settings.cast()?;
 privacy.SetIsPasswordAutosaveEnabled(false)?;
 privacy.SetIsGeneralAutofillEnabled(false)?;
 Ok(())
})().is_ok()};
let _=keyboard_hooks(&chrome,proxy.clone());let id=uid();let mut a=App{manual_full:false,video_full:None,window,chrome,context,_ui_context:ui_context,tabs:vec![Tab{info:TabInfo{id,title:String::new(),url:String::new(),loading:false,back:false,forward:false},view:None,zoom:1.0}],active:id,settings,dir,panel:String::new(),transfers:vec![],proxy,update:None,update_status:String::new(),checking:false,last_check:Instant::now(),smoke,first_ready:false,vault:None,vault_activity:Instant::now(),vault_smoke,chrome_ready,vault_privacy};let mut next_tick=Instant::now()+Duration::from_millis(300);
event_loop.run(move|e,_,flow|{*flow=ControlFlow::WaitUntil(next_tick);match e{
Event::WindowEvent{event:WindowEvent::CloseRequested,..}=>*flow=ControlFlow::Exit,
Event::WindowEvent{event:WindowEvent::Resized(_)|WindowEvent::ScaleFactorChanged{..},..}=>a.layout(),
Event::UserEvent(Msg::PageFullscreen(id,on))=>{
    if id==a.active && a.panel!="vault" && a.tabs[a.active_index()].view.is_some(){
        if on {a.panel.clear();a.video_full=Some(id);a.sync();}
        else if a.video_full==Some(id){a.video_full=None;}
        a.apply_full();
    }
},
Event::UserEvent(Msg::Escape)=>{if a.manual_full&&a.video_full.is_none(){a.restore();}},
Event::UserEvent(Msg::Ui(raw))=>a.ui(raw,flow),
Event::UserEvent(Msg::New(u))=>a.new_tab(&u),
Event::UserEvent(Msg::Title(id,t))=>{if let Some(i)=a.index(id){a.tabs[i].info.title=t.clone();a.sync();if a.smoke&&t=="Rusty local smoke OK"{
    a.toggle_full();
    assert!(a.full() && a.window.fullscreen().is_some());
    let (w,h)=a.size();
    assert_eq!(a.page_bounds().position,rect(0,0,w,h).position);
    a.toggle_full();
    assert!(!a.full() && a.window.fullscreen().is_none());
    std::process::exit(0)
}}},
Event::UserEvent(Msg::Navigate(id,u,loading))=>{if let Some(i)=a.index(id){if safe_web(&u){a.tabs[i].info.url=u;}a.tabs[i].info.loading=loading;a.sync();}},
Event::UserEvent(Msg::Download(d))=>{a.transfers.push(d);a.panel="downloads".into();a.layout();a.sync()},
Event::UserEvent(Msg::Update(r))=>{a.checking=false;match r{Ok(Some(u))=>{a.update_status=format!("New version: {}",u.version);a.update=Some(u);a.panel="settings".into();a.layout();},Ok(None)=>{a.update_status="Latest version installed".into();a.update=None;},Err(e)=>a.update_status=format!("Update check failed: {e}")};a.sync()},
Event::UserEvent(Msg::Staged(r))=>match r{Ok((staged,worker,hash))=>{let target=env::current_exe().unwrap();match Command::new(worker).arg("--apply-update").arg(target).arg(staged).arg(hash).spawn(){Ok(_)=>*flow=ControlFlow::Exit,Err(e)=>{a.update_status=e.to_string();a.sync();}}},Err(e)=>{a.update_status=e;a.sync();}},
Event::NewEvents(_)=>{if Instant::now()>=next_tick{a.tick();next_tick=Instant::now()+Duration::from_millis(300);*flow=ControlFlow::WaitUntil(next_tick);}},
_=>{}}});
}
fn main(){let args:Vec<_>=env::args().collect();if args.get(1).map(|s|s.as_str())==Some("--apply-update"){if let Err(e)=apply_update(&args){report(&e)}return}if let Err(e)=app(args.iter().any(|s|s=="--smoke"),args.iter().any(|s|s=="--vault-smoke")){if args.iter().any(|a|a=="--smoke"||a=="--vault-smoke"){let path=env::temp_dir().join(format!("rusty-smoke-{}",std::process::id())).join("startup-error.txt");let _=fs::write(path,e);}else{report(&e);}std::process::exit(1)}}
#[cfg(test)]mod tests{use super::*;#[test]fn urls(){assert_eq!(target("example.org/a"),"https://example.org/a");assert_eq!(target("я &"),"https://duckduckgo.com/?q=%D1%8F%20%26");assert!(target("javascript:alert(1)").starts_with("https://duckduckgo"));}#[test]fn manifest(){let h="a".repeat(64);assert!(parse_manifest(&format!("{VERSION} {h}")).unwrap().is_none());assert_eq!(parse_manifest(&format!("9.0.0 {h}")).unwrap().unwrap().version,"9.0.0");assert!(parse_manifest("9.0.0 bad").is_err());}#[test]fn proxy(){assert!(parse_proxy("127.0.0.1:8080").is_some());assert!(parse_proxy("example.org:8080").is_none());}#[test]fn appearance_roundtrip(){let dir=std::env::temp_dir().join(format!("rusty-appearance-test-{}",std::process::id()));let _=fs::remove_dir_all(&dir);fs::create_dir_all(&dir).unwrap();let mut s=Settings::default();s.accent="#42a5f5".into();assert!(valid_accent(&s.accent));assert!(!valid_accent("url(evil)"));let data="data:image/jpeg;base64,/9j/";save_wallpaper(&dir,data).unwrap();s.wallpaper=true;save_settings(&dir,&s);let read=load_settings(&dir);assert_eq!(read.accent,"#42a5f5");assert!(read.wallpaper);assert_eq!(read_wallpaper(&dir).as_deref(),Some(data));assert!(save_wallpaper(&dir,"data:text/html;base64,AAAA").is_err());let _=fs::remove_dir_all(dir);}}
