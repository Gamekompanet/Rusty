// WebKitGTK fullscreens the toplevel. GTK still allocates space for its
// toolbar and notebook header unless the browser explicitly hides them.
use super::*;

const FULLSCREEN: c_uint = 1 << 4;
const F11: c_uint = 0xffc8;
const ESC: c_uint = 0xff1b;

extern "C" {
    fn gtk_window_fullscreen(w:P);
    fn gtk_window_unfullscreen(w:P);
    fn gtk_widget_get_window(w:P)->P;
    fn gtk_widget_get_visible(w:P)->c_int;
    fn gtk_widget_hide(w:P);
    fn gtk_widget_show(w:P);
    fn gtk_notebook_get_type()->usize;
    fn gtk_notebook_get_show_tabs(w:P)->c_int;
    fn gtk_notebook_set_show_tabs(w:P,value:c_int);
    fn gdk_window_get_state(w:P)->c_uint;
    fn gdk_event_get_keyval(event:P,key:*mut c_uint)->c_int;
    fn g_object_get_data(w:P,name:*const c_char)->P;
    fn g_object_set_data(w:P,name:*const c_char,value:P);
}
unsafe fn enabled(w:P,flag:&CStr)->bool {
    !g_object_get_data(w,flag.as_ptr()).is_null()
}
unsafe fn mark(w:P,flag:&CStr,on:bool) {
    g_object_set_data(w,flag.as_ptr(),if on {w} else {null_mut()});
}
unsafe fn active(win:P)->bool {
    let native=gtk_widget_get_window(win);
    !native.is_null() && (gdk_window_get_state(native)&FULLSCREEN)!=0
}
unsafe fn update(win:P,full:bool){
    let mut list=Vec::new();
    collect(win,&mut list,0);
    for w in list {
        let bar=text(gtk_widget_get_name(w))=="bar";
        let tabs=is_a(w,gtk_notebook_get_type());
        if !bar && !tabs {continue}
        let shown=if bar {gtk_widget_get_visible(w)} else {gtk_notebook_get_show_tabs(w)};
        if full && shown!=0 {
            mark(w,c"rusty-hidden-fullscreen",true);
            if bar {gtk_widget_hide(w)} else {gtk_notebook_set_show_tabs(w,0)}
        } else if !full && enabled(w,c"rusty-hidden-fullscreen") {
            mark(w,c"rusty-hidden-fullscreen",false);
            if bar {gtk_widget_show(w)} else {gtk_notebook_set_show_tabs(w,1)}
        }
    }
}
unsafe extern "C" fn state(win:P,_event:P,_data:P)->c_int {
    update(win,active(win));
    0
}
unsafe extern "C" fn key(win:P,event:P,_data:P)->c_int {
    let mut k=0;
    if gdk_event_get_keyval(event,&mut k)==0 {return 0}
    if k==F11 || (k==ESC && enabled(win,c"rusty-f11")) {
        let enter=!active(win) && k==F11;
        mark(win,c"rusty-f11",enter);
        if enter {gtk_window_fullscreen(win)} else {gtk_window_unfullscreen(win)}
        return 1
    }
    0
}
pub unsafe fn install(bar:P){
    let win=gtk_widget_get_toplevel(bar);
    if !is_a(win,gtk_window_get_type()) {return}
    if !enabled(win,c"rusty-fullscreen-hooks") {
        mark(win,c"rusty-fullscreen-hooks",true);
        g_signal_connect_data(win,c"window-state-event".as_ptr(),state as *const () as P,null_mut(),null_mut(),0);
        g_signal_connect_data(win,c"key-press-event".as_ptr(),key as *const () as P,null_mut(),null_mut(),0);
    }
    // A tab rebuild can call show_all even when already fullscreen.
    if active(win){update(win,true)} else if enabled(bar,c"rusty-hidden-fullscreen"){update(win,false)}
}
