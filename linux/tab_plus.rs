use super::*;

const END: c_int = 1;

#[repr(C)]
#[derive(Default)]
struct Allocation { x:c_int, y:c_int, width:c_int, height:c_int }

extern "C" {
    fn gtk_notebook_get_type()->usize;
    fn gtk_notebook_get_n_pages(book:P)->c_int;
    fn gtk_notebook_get_nth_page(book:P,index:c_int)->P;
    fn gtk_notebook_get_tab_label(book:P,page:P)->P;
    fn gtk_notebook_get_action_widget(book:P,side:c_int)->P;
    fn gtk_notebook_set_action_widget(book:P,child:P,side:c_int);
    fn gtk_widget_get_child_visible(w:P)->c_int;
    fn gtk_widget_get_allocation(w:P,out:*mut Allocation);
    fn gtk_widget_size_allocate(w:P,rect:*const Allocation);
    fn gtk_widget_translate_coordinates(src:P,dst:P,x:c_int,y:c_int,dx:*mut c_int,dy:*mut c_int)->c_int;
    fn gtk_widget_set_tooltip_text(w:P,t:*const c_char);
    fn gtk_button_get_type()->usize;
    fn gtk_button_clicked(w:P);
}

unsafe fn toolbar_plus(w:P)->Option<P>{
    let mut list=Vec::new();
    collect(w,&mut list,0);
    list.into_iter().find(|&v|is_a(v,gtk_button_get_type()) && text(gtk_widget_get_name(v))=="plus")
}

unsafe extern "C" fn clicked(button:P,_:P){
    // Use the existing command and its focus/selection behavior.
    let mut list=Vec::new();
    collect(gtk_widget_get_toplevel(button),&mut list,0);
    for w in list {
        if text(gtk_widget_get_name(w))=="bar" {
            if let Some(add)=toolbar_plus(w){gtk_button_clicked(add);return}
        }
    }
}

// GTK reserves the trailing action slot even if the notebook overflows.
// Move it into the unused space immediately following the last visible label.
unsafe extern "C" fn position(book:P,area:*const Allocation,_:P){
    let add=gtk_notebook_get_action_widget(book,END);
    if add.is_null() || text(gtk_widget_get_name(add))!="rusty-tab-plus" {return}
    let mut button=Allocation::default();
    gtk_widget_get_allocation(add,&mut button);
    let mut edge=0;
    for i in 0..gtk_notebook_get_n_pages(book) {
        let page=gtk_notebook_get_nth_page(book,i);
        let label=gtk_notebook_get_tab_label(book,page);
        if label.is_null() || gtk_widget_get_child_visible(label)==0 {return}
        let mut r=Allocation::default();
        gtk_widget_get_allocation(label,&mut r);
        let (mut x,mut y)=(0,0);
        if gtk_widget_translate_coordinates(label,book,r.width,0,&mut x,&mut y)==0 {return}
        edge=edge.max(x);
    }
    if edge>0 && edge+15+button.width<=(*area).width {
        button.x=(*area).x+edge+15;
        gtk_widget_size_allocate(add,&button);
    }
}

pub unsafe fn install(all:&[P]){
    for &book in all {
        if !is_a(book,gtk_notebook_get_type()) {continue}
        let win=gtk_widget_get_toplevel(book);
        if !all.iter().any(|&v|text(gtk_widget_get_name(v))=="bar" &&
            gtk_widget_get_toplevel(v)==win && toolbar_plus(v).is_some()){continue}
        let mut add=gtk_notebook_get_action_widget(book,END);
        if add.is_null(){
            add=gtk_button_new_with_label(c"+".as_ptr());
            gtk_widget_set_name(add,c"rusty-tab-plus".as_ptr());
            g_signal_connect_data(add,c"clicked".as_ptr(),clicked as *const () as P,null_mut(),null_mut(),0);
            g_signal_connect_data(book,c"size-allocate".as_ptr(),position as *const () as P,null_mut(),null_mut(),1);
            gtk_notebook_set_action_widget(book,add,END);
            gtk_widget_show_all(add);
        }
        if text(gtk_widget_get_name(add))=="rusty-tab-plus" {
            let title=c(tr("Добавить вкладку","Add tab"));
            gtk_widget_set_tooltip_text(add,title.as_ptr());
            atk_object_set_name(gtk_widget_get_accessible(add),title.as_ptr());
        }
    }
}
