use super::*;
type Links = Vec<[String; 2]>;

extern "C" {
    fn gtk_button_get_label(w:P) -> *const c_char;
    fn gtk_entry_get_type() -> usize;
    fn gtk_widget_activate(w: P) -> c_int;
    fn gtk_widget_set_tooltip_text(w: P, s: *const c_char);
    fn gtk_combo_box_text_new() -> P;
    fn gtk_combo_box_text_append_text(w: P, s: *const c_char);
    fn gtk_combo_box_set_active(w: P, i: c_int);
    fn gtk_combo_box_get_active(w: P) -> c_int;
    fn gtk_entry_set_placeholder_text(w: P, s: *const c_char);
    fn g_uri_parse(s: *const c_char, flags: c_int, error: P) -> P;
    fn g_uri_get_host(uri: P) -> *const c_char;
    fn g_uri_get_userinfo(uri: P) -> *const c_char;
    fn g_uri_unref(uri: P);
}

fn normalize(input: &str) -> Option<(String, String)> {
    let v = input.trim();
    if v.is_empty() || v.contains('\\') || v.chars().any(|x| x.is_whitespace() || x.is_control()) {
        return None;
    }
    let bare = !v.contains("://");
    let mut url = if bare { format!("https://{v}") } else { v.to_owned() };
    let (_, rest) = url.split_once("://")?;
    if !url.starts_with("https://") && !url.starts_with("http://") { return None; }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    if !rest[end..].starts_with('/') { url.insert(url.len()-rest.len()+end, '/'); }
    let host = unsafe {
        let uri = g_uri_parse(c(&url).as_ptr(), 0, null_mut());
        if uri.is_null() { return None; }
        let h = text(g_uri_get_host(uri));
        let credentials = !g_uri_get_userinfo(uri).is_null();
        g_uri_unref(uri);
        if credentials { return None; }
        h
    };
    if host.is_empty() || (bare && !host.contains(['.', ':']) && host != "localhost") { return None; }
    Some((url,host))
}

fn read() -> Option<Links> {
    match fs::read(profile().join("bookmarks.json")) {
        Ok(b) => serde_json::from_slice(&b).ok(),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound => Some(vec![]),
        _ => None,
    }
}
fn write(links: &Links) -> std::io::Result<()> {
    let dir = profile();
    fs::create_dir_all(&dir)?;
    let tmp = dir.join("bookmarks.json.tmp");
    fs::write(&tmp,serde_json::to_vec(links)?)?;
    fs::rename(tmp,dir.join("bookmarks.json"))
}
unsafe fn address(bar: P) -> Option<P> {
    let mut widgets=vec![];
    collect(bar,&mut widgets,0);
    widgets.into_iter().find(|&w|is_a(w,gtk_entry_get_type()))
}

thread_local! {
    static SAVED: RefCell<Option<Links>> = RefCell::new(None);
}
unsafe fn refresh(star:P,bar:P) {
    let saved = address(bar).and_then(|e|normalize(&text(gtk_entry_get_text(e))))
        .is_some_and(|(url,_)|SAVED.with(|cache|cache.borrow_mut()
            .get_or_insert_with(||read().unwrap_or_default()).iter().any(|q|q[1]==url)));
    let label=if saved {"★"} else {"☆"};
    if text(gtk_button_get_label(star))!=label { gtk_button_set_label(star,c(label).as_ptr()); }
}

pub unsafe fn toolbar(bar: P) {
    if !is_a(bar,gtk_box_get_type()) { return; }
    let items=children(bar);
    if let Some(&star)=items.iter().find(|&&w|text(gtk_widget_get_name(w))=="rusty-bookmarks"){
        refresh(star,bar);return
    }
    let star=gtk_button_new_with_label(c"☆".as_ptr());
    gtk_widget_set_name(star,c"rusty-bookmarks".as_ptr());
    let tip=c(tr("Закладки","Bookmarks"));
    gtk_widget_set_tooltip_text(star,tip.as_ptr());
    atk_object_set_name(gtk_widget_get_accessible(star),tip.as_ptr());
    gtk_box_pack_start(bar,star,0,0,0);
    gtk_box_reorder_child(bar,star,items.len().saturating_sub(3) as c_int);
    g_signal_connect_data(star,c"clicked".as_ptr(),clicked as *const () as P,bar,null_mut(),0);
    gtk_widget_show_all(star);
}

struct Editor { links: Links, title: P, url: P, current: String }
unsafe extern "C" fn select(combo:P,data:P) {
    let ed=&*(data as *const Editor);
    let i=gtk_combo_box_get_active(combo);
    let (name,url)=match ed.links.get((i-1) as usize) {
        Some([n,u])=>(n.as_str(),u.as_str()),
        None=>("",ed.current.as_str()),
    };
    gtk_entry_set_text(ed.title,c(name).as_ptr());
    gtk_entry_set_text(ed.url,c(url).as_ptr());
}
unsafe extern "C" fn clicked(_:P,bar:P) {
    let Some(entry)=address(bar) else{return};
    let current=normalize(&text(gtk_entry_get_text(entry))).map(|x|x.0).unwrap_or_default();
    let data=read();
    let dialog=gtk_dialog_new();
    gtk_window_set_title(dialog,c(tr("Закладки","Bookmarks")).as_ptr());
    gtk_window_set_transient_for(dialog,gtk_widget_get_toplevel(bar));
    gtk_window_set_modal(dialog,1);
    gtk_window_set_default_size(dialog,440,-1);
    let area=gtk_dialog_get_content_area(dialog);
    let combo=gtk_combo_box_text_new();
    let ed=Editor{links:data.clone().unwrap_or_default(),title:gtk_entry_new(),url:gtk_entry_new(),current};
    gtk_combo_box_text_append_text(combo,c(tr("+ Новая закладка","+ New bookmark")).as_ptr());
    for [name,_] in &ed.links {
        gtk_combo_box_text_append_text(combo,c(&name.chars().take(42).collect::<String>()).as_ptr());
    }
    let status=gtk_label_new(null_mut());
    for w in [combo,ed.title,ed.url,status] {
        gtk_widget_set_margin_start(w,14);gtk_widget_set_margin_end(w,14);
        gtk_box_pack_start(area,w,0,1,6);
    }
    gtk_entry_set_placeholder_text(ed.title,c(tr("Название","Name")).as_ptr());
    gtk_entry_set_placeholder_text(ed.url,c"https://example.org".as_ptr());
    g_signal_connect_data(combo,c"changed".as_ptr(),select as *const () as P,&ed as *const Editor as P,null_mut(),0);
    let active=ed.links.iter().position(|q|q[1]==ed.current).map_or(0,|i|i+1);
    gtk_combo_box_set_active(combo,active as c_int);
    for (id,label) in [(1,tr("Открыть","Open")),(2,tr("Сохранить","Save")),(3,tr("Удалить","Remove")),(-7,tr("Закрыть","Close"))] {
        gtk_dialog_add_button(dialog,c(label).as_ptr(),id);
    }
    gtk_widget_show_all(dialog);
    g_object_ref(entry);
    loop {
        let action=gtk_dialog_run(dialog);
        if action<1 {break}
        let i=gtk_combo_box_get_active(combo);
        let mut next=ed.links.clone();
        let error=|msg:&str|gtk_label_set_text(status,c(msg).as_ptr());
        if action==3 {
            if i<=0 {error(tr("Выберите закладку","Select a bookmark"));continue}
            next.remove((i-1) as usize);
        } else {
            let Some((url,host))=normalize(&text(gtk_entry_get_text(ed.url))) else {
                error(tr("Проверьте адрес","Check address"));continue
            };
            if action==1 {
                gtk_entry_set_text(entry,c(&url).as_ptr());
                gtk_widget_activate(entry);break
            }
            if next.iter().enumerate().any(|(j,q)|j+1!=i as usize && q[1]==url){
                error(tr("Уже в закладках","Already bookmarked"));continue
            }
            let name=text(gtk_entry_get_text(ed.title));
            let item=[if name.trim().is_empty(){host}else{name.trim().to_owned()},url];
            if i>0 {next[(i-1) as usize]=item} else {next.push(item)}
        }
        if data.is_none() || read()!=data || write(&next).is_err(){
            error(tr("Не удалось сохранить. Откройте закладки заново.","Cannot save. Reopen bookmarks."));continue
        }
        SAVED.with(|cache|*cache.borrow_mut()=Some(next));
        break
    }
    gtk_widget_destroy(dialog);
    g_object_unref(entry);
}

#[test]
fn bookmark_addresses() {
    assert_eq!(normalize("example.org").unwrap().0,"https://example.org/");
    assert_eq!(normalize("http://localhost:8000?q=1#test").unwrap().0,"http://localhost:8000/?q=1#test");
    for v in ["","two words","javascript:alert(1)","file:///tmp/x","https://user:pw@example.org"] {
        assert!(normalize(v).is_none());
    }
}
