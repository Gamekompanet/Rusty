package com.gamekompanet.rusty;

import android.app.*;
import android.content.*;
import android.content.pm.*;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.*;
import android.graphics.drawable.*;
import android.net.Uri;
import android.os.*;
import android.text.InputType;
import android.view.*;
import android.view.inputmethod.*;
import android.webkit.*;
import android.widget.*;
import org.json.*;
import java.io.*;
import java.net.URL;
import java.net.URLConnection;
import java.net.HttpURLConnection;
import java.security.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.regex.Pattern;

/** Native Android TV chrome with a separate WebView for each tab and a shared Rust vault core. */
public final class MainActivity extends Activity {
 static { System.loadLibrary("rusty_android"); }
 private static native String nativeTarget(String input);
 private static native String nativeVault(String dir,String cmd,String payload);
 static final String VERSION="0.6.9", PACKAGE="com.gamekompanet.rusty";
 static final String ROOT="https://github.com/Gamekompanet/Rusty/releases/latest/download/";
 static final String CERT="ad4656d86967e9b411145299cd23733384650ef49a38aaa312ddb58908edcbd9";
 private final int BG=0xff15161c, BAR=0xff1e2028, CARD=0xff30323d, FG=0xfffaf5f2, MUTED=0xffbfc0cc;
 private int accent=0xffff935e;
 private android.content.SharedPreferences prefs;
 private final ArrayList<Tab> tabs=new ArrayList<>();
 private int active=0, nextId=1;
 private LinearLayout root, toolbar, tabsRow; private FrameLayout content;private EditText address; private Button back,forward,star;
 private String language="ru";private boolean suppressAddress=false;private Bitmap wallpaper;
 private final ExecutorService worker=Executors.newSingleThreadExecutor();
 private final Handler timer=new Handler(Looper.getMainLooper());
 private VaultDialog vaultDialog;private Runnable periodicCheck;
 private boolean updateChecking=false,updateAvailable=false,updatePrompted=false;
 private String offerVersion="",offerHash="";
  private final ArrayList<Long> downloads=new ArrayList<>();
 private int dp(float v){android.util.DisplayMetrics m=getResources().getDisplayMetrics();float scale=m.widthPixels>m.heightPixels?Math.min(m.widthPixels/1280f,m.heightPixels/720f):Math.min(m.density,m.widthPixels/530f);return Math.round(v*scale);}
 private String tr(String ru,String en){return language.equals("en")?en:ru;}
 private final class Tab {final int id=nextId++; WebView view;String url="",title=""; boolean loading=false; }
 @Override public void onCreate(Bundle state){
  super.onCreate(state);getWindow().setFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN,WindowManager.LayoutParams.FLAG_FULLSCREEN);
  getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
  prefs=getSharedPreferences("rusty",MODE_PRIVATE);accent=prefs.getInt("accent",0xffff935e);language=prefs.getString("lang","ru");
  try{JSONArray a=new JSONArray(prefs.getString("downloads","[]"));for(int i=0;i<a.length();i++)downloads.add(a.getLong(i));}catch(Exception ignored){}
  migrateBookmarks();loadWallpaper();tabs.add(new Tab());makeChrome();select(0);homeSearch.requestFocus();
  periodicCheck=()->{if(prefs.getBoolean("autoUpdate",true))checkUpdate(false);timer.postDelayed(periodicCheck,6*60*60*1000L);};timer.postDelayed(periodicCheck,3000);
 }
 private GradientDrawable rounded(int c,int radius,int border){GradientDrawable d=new GradientDrawable();d.setColor(c);d.setCornerRadius(dp(radius));if(border!=0)d.setStroke(dp(1.2f),border);return d;}
 private android.content.res.ColorStateList tint(int normal,int focused){return new android.content.res.ColorStateList(new int[][]{new int[]{android.R.attr.state_focused},new int[]{}},new int[]{focused,normal});}
 private android.graphics.drawable.StateListDrawable bg(int normal,boolean primary){android.graphics.drawable.StateListDrawable d=new android.graphics.drawable.StateListDrawable();d.addState(new int[]{android.R.attr.state_focused},rounded(primary?accent:0xff414450,9,accent));d.addState(new int[]{android.R.attr.state_pressed},rounded(0xff4a4b58,9,accent));d.addState(new int[]{},rounded(primary?accent:normal,9,0));return d;}
 private Button button(String text,String label,Runnable run,boolean primary){Button b=new Button(this);b.setText(text);b.setContentDescription(label);b.setAllCaps(false);b.setTextColor(primary?ink():FG);font(b,15);b.setStateListAnimator(null);b.setSingleLine(true);b.setEllipsize(android.text.TextUtils.TruncateAt.END);b.setPadding(dp(9),0,dp(9),0);b.setMinWidth(0);b.setMinimumWidth(0);b.setMinHeight(0);b.setMinimumHeight(0);b.setBackground(surface(0xff363947,0,9,primary));b.setFocusable(true);b.setOnClickListener(v->run.run());return b;}
 private TextView label(String t,int size,int color){TextView v=new TextView(this);v.setText(t);font(v,size);v.setTextColor(color);return v;}
 private LinearLayout col(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.VERTICAL);return l;}
 private LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.HORIZONTAL);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
 private void gap(LinearLayout l,int n){View v=new View(this);l.addView(v,new LinearLayout.LayoutParams(l.getOrientation()==LinearLayout.VERTICAL?1:dp(n),l.getOrientation()==LinearLayout.VERTICAL?dp(n):1));}
 private void addButton(LinearLayout l,String text,String label,Runnable f,boolean primary,int width){l.addView(button(text,label,f,primary),new LinearLayout.LayoutParams(width==0?LinearLayout.LayoutParams.WRAP_CONTENT:dp(width),dp(40)));gap(l,4);}
 private EditText field(String hint,boolean secret){EditText e=new EditText(this);e.setSingleLine(true);e.setTextColor(FG);e.setHintTextColor(MUTED);e.setHint(hint);font(e,15);e.setContentDescription(hint);e.setPadding(dp(12),0,dp(12),0);e.setBackground(bg(0xff242630,false));e.setInputType(secret?InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD:InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);e.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);return e;}
 private void keyboard(EditText e){e.requestFocus();((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).showSoftInput(e,InputMethodManager.SHOW_IMPLICIT);}
 private void hideKeyboard(){View v=getCurrentFocus();if(v!=null)((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(v.getWindowToken(),0);}
 private EditText homeSearch;
 private Button reload,homeButton;
 private HorizontalScrollView tabStrip;
 private View fullVideo;
 private WebChromeClient.CustomViewCallback videoCallback;
 private int ink(){return Color.luminance(accent)>.36?0xff211912:Color.WHITE;}
 private void font(TextView v,float n){v.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX,dp(n));}
 private StateListDrawable surface(int normal,int line,int radius,boolean primary){
  StateListDrawable s=new StateListDrawable();
  s.addState(new int[]{android.R.attr.state_pressed},rounded(primary?accent:0xff594539,radius,FG));
  for(int state:new int[]{android.R.attr.state_focused,android.R.attr.state_hovered})
   s.addState(new int[]{state},rounded(primary?accent:0xff443641,radius,primary?FG:accent));
  s.addState(new int[]{},rounded(primary?accent:normal,radius,line));
  return s;
 }
 private void sizeFocus(View b){
  b.setOnFocusChangeListener((v,f)->{float scale=f?1.045f:1;v.animate().scaleX(scale).scaleY(scale).setDuration(125).start();});
 }
 private void tool(Button b,int width,boolean primary){
  font(b,20);b.setPadding(0,0,0,0);b.setIncludeFontPadding(false);
  b.setBackground(surface(Color.TRANSPARENT,0,9,primary));sizeFocus(b);
  toolbar.addView(b,new LinearLayout.LayoutParams(dp(width),dp(36)));gap(toolbar,4);
 }
 private void editGo(EditText e){
  e.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
  e.setImeOptions(EditorInfo.IME_ACTION_GO);e.setSelectAllOnFocus(true);e.setOnClickListener(v->keyboard(e));
  e.setOnEditorActionListener((t,id,event)->{
   if(event!=null&&event.getKeyCode()==KeyEvent.KEYCODE_ENTER&&event.getAction()!=KeyEvent.ACTION_DOWN)return true;
   if(id==EditorInfo.IME_ACTION_GO||id==EditorInfo.IME_ACTION_SEARCH||id==EditorInfo.IME_ACTION_DONE||(event!=null&&event.getKeyCode()==KeyEvent.KEYCODE_ENTER)){
    go(e.getText().toString());return true;
   }return false;
  });
 }
 private void makeChrome(){
  root=col();root.setBackgroundColor(BG);toolbar=row();toolbar.setPadding(dp(13),0,dp(9),0);toolbar.setBackgroundColor(BAR);root.addView(toolbar,new LinearLayout.LayoutParams(-1,dp(52)));
  back=button("←",tr("Назад","Back"),()->{Tab t=tab();if(t.view!=null&&t.view.canGoBack())t.view.goBack();else goHome();},false);
  forward=button("→",tr("Вперёд","Forward"),()->{if(tab().view!=null&&tab().view.canGoForward())tab().view.goForward();},false);
  int w=getResources().getDisplayMetrics().widthPixels<dp(710)?29:36;
  tool(back,w,false);tool(forward,w,false);
  reload=button("↻",tr("Обновить","Reload"),()->{Tab t=tab();if(t.view!=null){if(t.loading){t.view.stopLoading();t.loading=false;sync();}else t.view.reload();}},false);
  tool(reload,w,false);
  homeButton=button("⌂",tr("Главная","Home"),this::goHome,false);tool(homeButton,w,false);
  gap(toolbar,5);
  address=field(tr("Поиск или адрес сайта","Search or enter an address"),false);
  address.setHint(tr("Адрес сайта или поиск в DuckDuckGo","Search DuckDuckGo or enter an address"));
  address.setBackground(surface(0xff121319,0xff373842,12,false));font(address,14);editGo(address);
  toolbar.addView(address,new LinearLayout.LayoutParams(0,dp(36),1));gap(toolbar,10);
  star=button("☆",tr("Закладки","Bookmarks"),()->{
   Tab t=tab();editBookmark(findBookmark(t.url),t.title,t.url);
  },false);
  tool(star,w,false);
  tool(button("↓",tr("Загрузки","Downloads"),this::showDownloads,false),w,false);
  tool(button("🔑",tr("Пароли","Passwords"),this::showVault,false),w,false);
  tool(button("⚙",tr("Настройки","Settings"),this::showSettings,false),w,false);
  tool(button("+",tr("Новая вкладка","New tab"),()->newTab(""),true),w,true);
  tabStrip=new HorizontalScrollView(this);tabStrip.setFocusable(false);tabStrip.setHorizontalScrollBarEnabled(false);tabStrip.setBackgroundColor(0xff171820);
  tabsRow=row();tabsRow.setPadding(dp(6),0,dp(6),0);tabStrip.addView(tabsRow,new HorizontalScrollView.LayoutParams(-2,-1));
  root.addView(tabStrip,new LinearLayout.LayoutParams(-1,dp(40)));
  content=new FrameLayout(this);root.addView(content,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);
 }
 private Tab tab(){return tabs.get(active);}
 private void renderTabs(){
  tabsRow.removeAllViews();
  int tabWidth=Math.max(138,Math.min(190,(int)((getResources().getDisplayMetrics().widthPixels-dp(52))/(float)dp(100)*100/tabs.size())-4));
  for(int i=0;i<tabs.size();i++){
   final int index=i;Tab t=tabs.get(i);boolean selected=index==active;
   LinearLayout item=row();item.setBackground(rounded(selected?0xff30313a:0xff171820,8,selected?0xff484a55:0));
   Button name=button(t.title.isEmpty()?tr("Новая вкладка","New tab"):t.title,tr("Вкладка","Tab")+" "+(i+1),()->{select(index);focusContent();},false);
   name.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);name.setSingleLine(true);name.setEllipsize(android.text.TextUtils.TruncateAt.END);
   font(name,14);name.setTextColor(selected?FG:0xffa6a6af);name.setBackground(surface(0,0,8,false));
   item.addView(name,new LinearLayout.LayoutParams(0,dp(30),1));
   Button x=button("×",tr("Закрыть вкладку","Close tab"),()->{closeTab(index);focusContent();},false);
   x.setPadding(0,0,0,0);x.setBackground(surface(0,0,8,false));font(x,17);item.addView(x,new LinearLayout.LayoutParams(dp(31),dp(30)));
   LinearLayout wrap=col();wrap.addView(item,new LinearLayout.LayoutParams(dp(tabWidth),dp(30)));
   View line=new View(this);line.setBackgroundColor(selected?accent:0);LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,dp(2));lp.setMargins(dp(6),0,dp(6),0);wrap.addView(line,lp);
   tabsRow.addView(wrap);gap(tabsRow,4);
   if(selected)wrap.post(()->{if(wrap.isAttachedToWindow()&&tab()==t)wrap.requestRectangleOnScreen(new Rect(0,0,wrap.getWidth(),wrap.getHeight()),true);});
  }
  Button add=button("+",tr("Добавить вкладку","Add tab"),()->newTab(""),false);
  add.setPadding(0,0,0,0);font(add,20);add.setBackground(surface(0,0,8,false));
  tabsRow.addView(add,new LinearLayout.LayoutParams(dp(32),dp(30)));
  if(active==tabs.size()-1)add.post(()->{
   if(add.isAttachedToWindow())add.requestRectangleOnScreen(new Rect(0,0,add.getWidth(),add.getHeight()),true);
  });
 }
 private void focusContent(){if(tab().view!=null)tab().view.requestFocus();else if(homeSearch!=null)homeSearch.requestFocus();}
 private void sync(){
  Tab t=tab();if(!address.hasFocus()||suppressAddress)address.setText(t.url);
  boolean saved=findBookmark(t.url)!=null;
  star.setText(saved?"★":"☆");star.setTextColor(saved?accent:FG);
  star.setContentDescription(saved?tr("Изменить закладку","Edit bookmark"):tr("Добавить закладку","Add bookmark"));
  back.setEnabled(!t.url.isEmpty());forward.setEnabled(t.view!=null&&t.view.canGoForward());
  back.setAlpha(back.isEnabled()?1f:.38f);forward.setAlpha(forward.isEnabled()?1f:.38f);
  reload.setText(t.loading?"×":"↻");reload.setContentDescription(t.loading?tr("Остановить","Stop"):tr("Обновить","Reload"));
 }
 private void updateTitle(Tab t){
  if(t==tab())sync();int i=tabs.indexOf(t);if(i<0)return;
  LinearLayout wrap=(LinearLayout)tabsRow.getChildAt(i*2);if(wrap==null)return;
  Button title=(Button)((LinearLayout)wrap.getChildAt(0)).getChildAt(0);
  title.setText(t.title.isEmpty()?tr("Новая вкладка","New tab"):t.title);
 }

 private void select(int i){if(i<0||i>=tabs.size())return;hideKeyboard();if(!tabs.isEmpty()&&active<tabs.size()&&tabs.get(active).view!=null)tabs.get(active).view.onPause();active=i;content.removeAllViews();Tab t=tab();if(t.url.isEmpty()||t.view==null)showHome();else{if(t.view.getParent()!=null)((android.view.ViewGroup)t.view.getParent()).removeView(t.view);content.addView(t.view,new FrameLayout.LayoutParams(-1,-1));t.view.onResume();}suppressAddress=true;sync();suppressAddress=false;renderTabs();}
 private void newTab(String u){if(tabs.size()>=16){toast(tr("Открыто слишком много вкладок","Too many tabs"));return;}tabs.add(new Tab());select(tabs.size()-1);if(!u.isEmpty())go(u);else focusContent();}
 private void closeTab(int i){if(i<0||i>=tabs.size())return;Tab t=tabs.remove(i);if(t.view!=null){if(t.view.getParent()!=null)((android.view.ViewGroup)t.view.getParent()).removeView(t.view);t.view.stopLoading();t.view.destroy();}if(tabs.isEmpty())tabs.add(new Tab());if(i<active)active--;else if(i==active)active=Math.min(active,tabs.size()-1);select(active);}
 private void goHome(){Tab t=tab();if(t.view!=null){content.removeAllViews();t.view.stopLoading();t.view.destroy();t.view=null;}t.title="";t.url="";t.loading=false;select(active);focusContent();}
 private boolean web(String u){return u!=null&&(u.startsWith("https://")||u.startsWith("http://"));}
 private void go(String input){String u=nativeTarget(input);if(u==null||u.isEmpty()){goHome();return;}if(!web(u)){toast(tr("Неподдерживаемый адрес","Unsupported address"));return;}hideKeyboard();Tab t=tab();t.url=u;t.title=u;try{if(t.view==null)t.view=createWeb(t);select(active);t.view.loadUrl(u);t.view.requestFocus();}catch(Exception e){toast(tr("Не удалось открыть WebView","Unable to open WebView"));goHome();}}
 @SuppressWarnings("SetJavaScriptEnabled") private WebView createWeb(Tab t){
  WebView w=new WebView(this);w.setBackgroundColor(BG);w.setFocusable(true);w.setFocusableInTouchMode(true);WebSettings s=w.getSettings();s.setJavaScriptEnabled(true);s.setDomStorageEnabled(true);s.setAllowFileAccess(false);s.setAllowContentAccess(false);s.setAllowFileAccessFromFileURLs(false);s.setAllowUniversalAccessFromFileURLs(false);s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);s.setMediaPlaybackRequiresUserGesture(true);s.setBuiltInZoomControls(true);s.setDisplayZoomControls(false);s.setUseWideViewPort(true);s.setLoadWithOverviewMode(true);s.setSaveFormData(false);s.setJavaScriptCanOpenWindowsAutomatically(false);if(Build.VERSION.SDK_INT>=26)s.setSafeBrowsingEnabled(true);
  CookieManager.getInstance().setAcceptCookie(true);CookieManager.getInstance().setAcceptThirdPartyCookies(w,false);
  w.setWebViewClient(new WebViewClient(){
   @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest r){return !web(r.getUrl().toString());}
   @Override public void onPageStarted(WebView v,String u,Bitmap b){if(t.view==v&&web(u)){t.url=u;t.loading=true;updateTitle(t);}}
   @Override public void onPageFinished(WebView v,String u){if(t.view==v&&web(u)){t.url=u;t.loading=false;updateTitle(t);}}
   @Override public void onReceivedError(WebView v,WebResourceRequest req,WebResourceError err){if(req.isForMainFrame())toast(tr("Не удалось загрузить страницу","Page failed to load"));}
  });
  w.setWebChromeClient(new WebChromeClient(){
  @Override public void onShowCustomView(View view,CustomViewCallback cb){
   if(fullVideo!=null||tab()!=t){cb.onCustomViewHidden();return;}
   fullVideo=view;videoCallback=cb;
   ((FrameLayout)findViewById(android.R.id.content)).addView(view,new FrameLayout.LayoutParams(-1,-1));
   root.setVisibility(View.GONE);view.requestFocus();
  }
  @Override public void onHideCustomView(){leaveVideo();}
 @Override public void onReceivedTitle(WebView v,String title){if(t.view!=v)return;t.title=title==null?"":title;updateTitle(t);}});
  w.setDownloadListener((u,agent,disposition,mime,length)->{if(!web(u))return;new AlertDialog.Builder(this).setTitle(tr("Скачать файл?","Download file?")).setMessage(URLUtil.guessFileName(u,disposition,mime)).setPositiveButton(tr("Скачать","Download"),(d,x)->download(u,agent,disposition,mime)).setNegativeButton(tr("Отмена","Cancel"),null).show();});
  return w;
 }
 private final class Landscape extends View{
  final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG);
  final Path[] hills=new Path[4];
  final int[] colors={0xff603e47,0xff362d40,0xff211f2c,0xff14151d};
  Shader sky,sun;float r,y;
  Landscape(){super(MainActivity.this);}
  Path hill(float w,float h,int... vertices){
   Path path=new Path();
   for(int i=0;i<vertices.length;i+=2){
    float px=w*vertices[i]/1440f,py=h*(.68f+.32f*vertices[i+1]/300f);
    if(i==0)path.moveTo(px,py);else path.lineTo(px,py);
   }
   path.lineTo(w,h);path.lineTo(0,h);path.close();return path;
  }
  @Override protected void onSizeChanged(int width,int height,int oldW,int oldH){
   float w=width,h=height;if(w<1||h<1)return;
   sky=new LinearGradient(0,0,0,h,new int[]{0xff12131a,0xff302637,0xff784133},new float[]{0,.70f,1},Shader.TileMode.CLAMP);
   r=Math.min(Math.min(dp(83),w*.07f),h*.17f);y=h*.84f-r;
   sun=new LinearGradient(0,y-r,0,y+r,0xffffbf81,0xfffb895d,Shader.TileMode.CLAMP);
   hills[0]=hill(w,h,0,120,180,80,350,155,490,99,724,193,908,125,1100,210,1280,110,1440,163);
   hills[1]=hill(w,h,0,100,177,160,295,142,530,228,662,180,830,204,960,157,1050,199,1260,128,1440,56);
   hills[2]=hill(w,h,0,54,120,119,298,168,473,204,650,266,790,220,934,237,1180,166,1304,166,1440,122);
   hills[3]=hill(w,h,0,155,200,224,350,231,620,290,960,258,1150,236,1440,165);
  }
  @Override protected void onDraw(Canvas c){
   float w=getWidth(),h=getHeight();if(sky==null)return;
   p.setShader(null);p.setColor(Color.WHITE);
   if(wallpaper!=null){float scale=Math.max(w/wallpaper.getWidth(),h/wallpaper.getHeight());float bw=wallpaper.getWidth()*scale,bh=wallpaper.getHeight()*scale;c.drawBitmap(wallpaper,null,new RectF((w-bw)/2,(h-bh)/2,(w+bw)/2,(h+bh)/2),p);c.drawColor(0x3d0f1018);return;}
   p.setShader(sky);c.drawRect(0,0,w,h,p);p.setShader(null);
   p.setColor(0x0eff9562);c.drawCircle(w*.757f,y,r+Math.min(dp(20),r*.25f),p);
   p.setColor(Color.WHITE);p.setShader(sun);c.drawCircle(w*.757f,y,r,p);p.setShader(null);
   for(int i=0;i<hills.length;i++){p.setColor(colors[i]);c.drawPath(hills[i],p);}
  }
 }
 private Button chip(String text,String desc,Runnable run){
  Button b=button(text,desc,run,false);b.setBackground(surface(0xff302d38,0xff494552,12,false));font(b,14);b.setPadding(dp(14),0,dp(14),0);sizeFocus(b);return b;
 }
 private void showHome(){
  content.addView(new Landscape(),new FrameLayout.LayoutParams(-1,-1));
  ScrollView sc=new ScrollView(this);sc.setFocusable(false);sc.setFillViewport(true);sc.setVerticalScrollBarEnabled(false);
  LinearLayout center=col();center.setGravity(Gravity.CENTER);center.setPadding(dp(12),dp(8),dp(12),dp(52));sc.addView(center,new ScrollView.LayoutParams(-1,-2));content.addView(sc,new FrameLayout.LayoutParams(-1,-1));
  TextView name=label("",68,FG);android.text.SpannableString logo=new android.text.SpannableString("rusty.");
  logo.setSpan(new android.text.style.ForegroundColorSpan(accent),5,6,0);name.setText(logo);name.setIncludeFontPadding(false);name.setLetterSpacing(-.058f);
  name.setTypeface(Typeface.create("sans-serif-black",Typeface.NORMAL));name.setGravity(Gravity.CENTER);
  if(wallpaper!=null)name.setShadowLayer(dp(10),0,dp(2),0x80000000);
  center.addView(name,new LinearLayout.LayoutParams(-2,dp(78)));gap(center,21);
  LinearLayout search=row();EditText query=field(tr("Поиск в DuckDuckGo или адрес сайта","Search DuckDuckGo or enter URL"),false);homeSearch=query;
  editGo(query);query.setBackground(surface(0xff272731,0xff494752,12,false));query.setPadding(dp(14),0,dp(14),0);
  query.setHintTextColor(0xffb4b1bd);search.addView(query,new LinearLayout.LayoutParams(0,dp(48),1));gap(search,6);
  Button enter=button("→",tr("Открыть","Go"),()->go(query.getText().toString()),true);font(enter,23);enter.setPadding(0,0,0,0);sizeFocus(enter);
  search.addView(enter,new LinearLayout.LayoutParams(dp(48),dp(48)));
  center.addView(search,new LinearLayout.LayoutParams(Math.min(dp(472),getResources().getDisplayMetrics().widthPixels-dp(42)),dp(48)));gap(center,18);
  center.addView(label(tr("Закладки · удерживайте OK для изменения","Bookmarks · hold OK to edit"),13,MUTED));
  gap(center,8);
  ArrayList<String[]> items=quickLinks();
  int cols=Math.max(1,Math.min(6,(getResources().getDisplayMetrics().widthPixels-dp(36))/dp(112)));
  LinearLayout line=null;
  for(int i=0;i<=items.size();i++){
   if(i%cols==0){line=row();line.setGravity(Gravity.CENTER_HORIZONTAL);center.addView(line,new LinearLayout.LayoutParams(-1,-2));}
   Button tile;
   if(i==items.size()){
    tile=chip("+",tr("Добавить сайт","Add site"),()->editBookmark(null,"",""));font(tile,24);
   }else{
    String[] item=items.get(i);
    String siteName=item[0];
    String initial=siteName.substring(0,siteName.offsetByCodePoints(0,1)).toUpperCase(Locale.ROOT);
    tile=chip(initial+"\n"+siteName,siteName,()->go(item[1]));
    tile.setSingleLine(false);tile.setMaxLines(2);tile.setGravity(Gravity.CENTER);
    tile.setPadding(dp(6),0,dp(6),0);
    tile.setOnLongClickListener(v->{editBookmark(item,item[0],item[1]);return true;});
   }
   LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(dp(104),dp(78));
   lp.setMargins(dp(4),dp(4),dp(4),dp(4));line.addView(tile,lp);
  }
 }
 private String bookmarkUrl(String raw){
  if(raw==null)return "";
  String v=raw.trim();
  if(v.isEmpty()||v.contains("\\")||v.matches(".*\\s.*"))return "";
  boolean bare=!v.contains("://");
  try{
   java.net.URI u=new java.net.URI(bare?"https://"+v:v);
   String h=u.getHost();
   if(h==null||u.getUserInfo()!=null||u.getPort()>65535||!web(u.toString()))return "";
   if(bare&&!h.contains(".")&&!h.equals("localhost")&&!h.startsWith("["))return "";
   return u.getRawPath().isEmpty()?u.toString().replaceFirst("(?=[?#]|$)","/"):u.toString();
  }catch(Exception e){return "";}
 }
 private String hostOf(String u){return Uri.parse(u).getHost().replaceFirst("^www\\.","");}
 private void migrateBookmarks(){
  if(!prefs.contains("bookmarks")||prefs.getBoolean("marksMigrated067",false))return;
  try{
   JSONArray legacy=new JSONArray(prefs.getString("bookmarks","[]"));
   ArrayList<String[]> links=quickLinks();
   HashSet<String> seen=new HashSet<>();
   for(String[] pair:links)seen.add(pair[1]);
   for(int i=0;i<legacy.length();i++){
    String u=bookmarkUrl(legacy.optString(i,""));
    if(!u.isEmpty()&&seen.add(u))links.add(new String[]{hostOf(u),u});
   }
   prefs.edit().putString("quick",encodeMarks(links)).putBoolean("marksMigrated067",true).apply();
  }catch(JSONException ignored){/* Leave original preferences intact. */}
 }
 private String encodeMarks(ArrayList<String[]> list)throws JSONException{
  JSONArray a=new JSONArray();
  for(String[] x:list)a.put(new JSONObject().put("name",x[0]).put("url",x[1]));
  return a.toString();
 }
 private ArrayList<String[]> quickLinks(){
  ArrayList<String[]> out=new ArrayList<>();
  if(!prefs.contains("quick")){
   for(String host:new String[]{"www.youtube.com","github.com","modrinth.com","wiki.archlinux.org"}){
    String u="https://"+host+"/";out.add(new String[]{hostOf(u),u});
   }
   return out;
  }
  try{
   JSONArray a=new JSONArray(prefs.getString("quick","[]"));
   for(int i=0;i<a.length();i++){
    JSONObject o=a.optJSONObject(i);if(o==null)continue;
    String u=bookmarkUrl(o.optString("url",""));if(u.isEmpty())continue;
    String name=o.optString("name","").trim();
    out.add(new String[]{name.isEmpty()?hostOf(u):name,u});
   }
  }catch(JSONException ignored){}
  return out;
 }
 private String[] findBookmark(String url){
  String key=bookmarkUrl(url);if(key.isEmpty())return null;
  for(String[] item:quickLinks())if(item[1].equals(key))return item;
  return null;
 }
 private void editBookmark(String[] old,String title,String url){
  Dialog d=new Dialog(this);
  LinearLayout box=panel(d,tr("Закладки","Bookmarks"));
  EditText name=field(tr("Название","Name"),false),addr=field(tr("Адрес","Address"),false);
  name.setText(title);addr.setText(url);
  for(EditText f:new EditText[]{name,addr}){
   gap(box,10);box.addView(f,new LinearLayout.LayoutParams(-1,dp(44)));
  }
  gap(box,12);
  option(box,tr("Сохранить","Save"),()->{
   String u=bookmarkUrl(addr.getText().toString());
   if(u.isEmpty()){addr.setError(tr("Проверьте адрес","Check address"));addr.requestFocus();return;}
   if(findBookmark(u)!=null&&(old==null||!old[1].equals(u))){
    addr.setError(tr("Уже в закладках","Already bookmarked"));addr.requestFocus();return;
   }
   String n=name.getText().toString().trim();
   commitBookmark(d,old,new String[]{n.isEmpty()?hostOf(u):n,u});
  },true);
  if(old!=null){gap(box,8);option(box,tr("Удалить","Remove"),()->commitBookmark(d,old,null),false);}
  d.show();(url.isEmpty()?addr:name).requestFocus();
 }
 private void commitBookmark(Dialog d,String[] old,String[] next){
  ArrayList<String[]> list=quickLinks();
  if(old==null)list.add(next);
  else for(int i=0;i<list.size();i++)if(list.get(i)[1].equals(old[1])){
   if(next==null)list.remove(i);else list.set(i,next);break;
  }
  try{
   prefs.edit().putString("quick",encodeMarks(list)).apply();
  }catch(JSONException e){toast(tr("Ошибка сохранения","Save failed"));return;}
  d.dismiss();hideKeyboard();
  if(tab().view==null)select(active);else sync();
 }
 private void place(Dialog d,LinearLayout body,int width){
  d.requestWindowFeature(Window.FEATURE_NO_TITLE);
  ScrollView sc=new ScrollView(this);sc.setFillViewport(false);sc.setVerticalScrollBarEnabled(false);
  body.setPadding(dp(18),dp(16),dp(18),dp(18));sc.addView(body);sc.setBackground(rounded(BAR,16,0xff444651));sc.setClipToOutline(true);
  d.setContentView(sc);Window w=d.getWindow();w.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));w.setDimAmount(.22f);
  w.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
  d.setCanceledOnTouchOutside(true);
  d.setOnShowListener(x->{
   w.setGravity(Gravity.TOP|Gravity.RIGHT);WindowManager.LayoutParams lp=w.getAttributes();
   lp.x=dp(13);lp.y=dp(101);lp.width=Math.min(dp(width),getResources().getDisplayMetrics().widthPixels-dp(26));lp.height=Math.max(dp(160),root.getHeight()-lp.y-dp(12));w.setAttributes(lp);
   sc.setTranslationX(dp(46));sc.setAlpha(.2f);sc.animate().translationX(0).alpha(1).setDuration(175).start();
  });
 }
 private LinearLayout panel(Dialog d,String title){
  LinearLayout b=col();place(d,b,360);LinearLayout header=row();
  TextView h=label(title,20,FG);h.setTypeface(null,Typeface.BOLD);header.addView(h,new LinearLayout.LayoutParams(0,-2,1));
  Button close=button("×",tr("Закрыть","Close"),d::dismiss,false);close.setBackground(surface(0,0,9,false));font(close,21);
  header.addView(close,new LinearLayout.LayoutParams(dp(36),dp(36)));b.addView(header);return b;
 }
 private LinearLayout card(LinearLayout box,String title){
  gap(box,12);LinearLayout part=col();part.setBackground(rounded(0xff292b36,12,0));part.setPadding(dp(14),dp(14),dp(14),dp(14));box.addView(part);
  TextView t=label(title,16,FG);t.setTypeface(null,Typeface.BOLD);t.setMaxLines(2);t.setEllipsize(android.text.TextUtils.TruncateAt.MIDDLE);part.addView(t);gap(part,9);return part;
 }
 private void option(LinearLayout box,String title,Runnable run,boolean primary){
  Button b=button(title,title,run,primary);box.addView(b,new LinearLayout.LayoutParams(-1,dp(40)));
 }
 private void showDownloads(){
  DownloadManager dm=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
  Dialog d=new Dialog(this);LinearLayout box=panel(d,tr("Загрузки","Downloads"));
  LinearLayout tools=row();gap(box,10);box.addView(tools);
  addButton(tools,tr("Открыть папку","Open folder"),tr("Открыть папку","Open folder"),()->{try{startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS));}catch(Exception e){toast(tr("Нет файлового менеджера","No file manager"));}},false,0);
  ArrayList<Long> all=new ArrayList<>(downloads);Collections.reverse(all);
  HashMap<Long,TextView> stats=new HashMap<>();HashMap<Long,ProgressBar> bars=new HashMap<>();HashMap<Long,Button> actions=new HashMap<>();
  if(all.isEmpty()){gap(box,18);box.addView(label(tr("Загрузок пока нет","No downloads yet"),15,MUTED));}
  for(long id:all){
   LinearLayout part=card(box,tr("Загрузка","Download"));TextView detail=label("",14,MUTED);part.addView(detail);stats.put(id,detail);
   ProgressBar pb=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);pb.setProgressTintList(android.content.res.ColorStateList.valueOf(accent));part.addView(pb,new LinearLayout.LayoutParams(-1,dp(22)));bars.put(id,pb);
   Button b=button("","",()->{},false);b.setEnabled(false);part.addView(b,new LinearLayout.LayoutParams(-1,dp(38)));actions.put(id,b);
  }
  Runnable poll=new Runnable(){public void run(){
   if(!d.isShowing()||all.isEmpty())return;
   long[] ids=new long[all.size()];for(int i=0;i<ids.length;i++)ids[i]=all.get(i);
   boolean pending=false;
   try(Cursor cur=dm.query(new DownloadManager.Query().setFilterById(ids))){
    while(cur!=null&&cur.moveToNext()){
     long id=cur.getLong(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_ID));
     TextView detail=stats.get(id);if(detail==null)continue;
     ((TextView)((LinearLayout)detail.getParent()).getChildAt(0)).setText(cur.getString(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE)));
     long got=cur.getLong(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR)),total=cur.getLong(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES));
     int st=cur.getInt(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));boolean done=st==DownloadManager.STATUS_SUCCESSFUL,failed=st==DownloadManager.STATUS_FAILED;
     int pc=done?100:total>0?(int)Math.min(100,got*100/total):0;
     ProgressBar pb=bars.get(id);pb.setIndeterminate(total<=0&&!failed&&!done);pb.setProgress(pc);
     detail.setText((done?tr("Готово","Complete"):failed?tr("Ошибка","Failed"):total>0?pc+"%":tr("Загрузка","Downloading"))+"  ·  "+android.text.format.Formatter.formatShortFileSize(MainActivity.this,Math.max(0,got)));
     Button b=actions.get(id);b.setEnabled(true);b.setText(done?tr("Открыть файл","Open file"):failed?tr("Убрать","Dismiss"):tr("Отменить","Cancel"));b.setContentDescription(b.getText());
     b.setOnClickListener(v->{
      if(done){try{Uri u=dm.getUriForDownloadedFile(id);if(u==null)throw new IOException();startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(u,dm.getMimeTypeForDownloadedFile(id)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));}catch(Exception e){toast(tr("Не удалось открыть файл","Could not open file"));}}
      else{if(!failed)dm.remove(id);downloads.remove(Long.valueOf(id));prefs.edit().putString("downloads",new JSONArray(downloads).toString()).apply();d.dismiss();showDownloads();}
     });pending|=!done&&!failed;
    }
   }catch(Exception e){toast(tr("Не удалось получить список","Unable to read downloads"));}
   if(pending)timer.postDelayed(this,800);
  }};
  d.setOnDismissListener(x->timer.removeCallbacks(poll));d.show();poll.run();
 }
 private void showSettings(){
  Dialog d=new Dialog(this);LinearLayout box=panel(d,tr("Настройки","Settings"));
  LinearLayout langs=row();LinearLayout l=card(box,tr("Язык интерфейса","Interface language"));l.addView(langs);
  addButton(langs,"Русский","Русский",()->setLanguage("ru",d),language.equals("ru"),136);
  addButton(langs,"English","English",()->setLanguage("en",d),language.equals("en"),136);
  LinearLayout theme=card(box,tr("Оформление","Appearance"));option(theme,tr("Тема и обои   ›","Theme and wallpaper   ›"),()->{d.dismiss();showTheme();},false);
  LinearLayout updates=card(box,"rusty "+VERSION+"   ·   Android TV");
  Switch auto=new Switch(this);auto.setText(tr("Автообновление","Automatic updates"));auto.setTextColor(FG);font(auto,15);auto.setFocusable(true);auto.setBackground(surface(0,0,9,false));
  auto.setChecked(prefs.getBoolean("autoUpdate",true));auto.setOnCheckedChangeListener((b,x)->prefs.edit().putBoolean("autoUpdate",x).apply());updates.addView(auto,new LinearLayout.LayoutParams(-1,dp(42)));gap(updates,6);
  option(updates,tr("Проверить обновления","Check updates"),()->{d.dismiss();checkUpdate(true);},true);
  d.show();
 }
 private void showTheme(){
  Dialog d=new Dialog(this);LinearLayout box=panel(d,tr("Оформление","Appearance"));
  LinearLayout color=card(box,tr("Цвет темы","Theme accent"));LinearLayout colors=row();
  for(int c:new int[]{0xffff935e,0xff42a5f5,0xffa78bfa,0xff62d4a2,0xfff06470,0xffe9c46a}){
   Button b=button(c==accent?"✓":"●",String.format("#%06X",c&0xffffff),()->applyAccent(c,d),false);
   b.setTextColor(c);b.setPadding(0,0,0,0);font(b,24);colors.addView(b,new LinearLayout.LayoutParams(0,dp(41),1));gap(colors,4);
  }
  color.addView(colors);gap(color,9);EditText hex=field("#RRGGBB",false);hex.setText(String.format("#%06X",accent&0xffffff));hex.setSelectAllOnFocus(true);hex.setOnClickListener(v->keyboard(hex));color.addView(hex,new LinearLayout.LayoutParams(-1,dp(42)));gap(color,8);
  option(color,tr("Применить цвет","Apply color"),()->{String value=hex.getText().toString().trim();if(value.matches("#[0-9A-Fa-f]{6}"))applyAccent(Color.parseColor(value),d);else toast(tr("Введите #RRGGBB","Enter #RRGGBB"));},true);
  LinearLayout wall=card(box,tr("Обои главной страницы","New-tab wallpaper"));Landscape preview=new Landscape();wall.addView(preview,new LinearLayout.LayoutParams(-1,dp(104)));gap(wall,9);
  option(wall,tr("Выбрать обои","Choose wallpaper"),()->{try{Intent i=new Intent(Intent.ACTION_OPEN_DOCUMENT);i.setType("image/*");i.addCategory(Intent.CATEGORY_OPENABLE);startActivityForResult(i,41);d.dismiss();}catch(Exception e){toast(tr("Нет файлового менеджера","No file picker"));}},false);gap(wall,6);
  option(wall,tr("Стандартные обои","Default wallpaper"),()->{new File(getFilesDir(),"wallpaper.png").delete();wallpaper=null;d.dismiss();rebuild();},false);
  d.setOnCancelListener(x->showSettings());d.show();
 }
 private void applyAccent(int color,Dialog d){accent=color;prefs.edit().putInt("accent",accent).apply();d.dismiss();rebuild();showTheme();}

 private void download(String u,String agent,String disposition,String mime){try{
  DownloadManager.Request r=new DownloadManager.Request(Uri.parse(u));String name=URLUtil.guessFileName(u,disposition,mime).replaceAll("[/\\\\]","_");r.setTitle(name);r.setMimeType(mime);r.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);r.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,name);if(agent!=null)r.addRequestHeader("User-Agent",agent);String cookie=CookieManager.getInstance().getCookie(u);if(cookie!=null)r.addRequestHeader("Cookie",cookie);long id=((DownloadManager)getSystemService(DOWNLOAD_SERVICE)).enqueue(r);downloads.add(id);prefs.edit().putString("downloads",new JSONArray(downloads).toString()).apply();showDownloads();
 }catch(Exception e){toast(tr("Не удалось скачать файл","Download failed"));}}

 private void toast(String t){Toast.makeText(this,t,Toast.LENGTH_SHORT).show();}
 private void leaveVideo(){if(fullVideo==null)return;View v=fullVideo;fullVideo=null;if(v.getParent() instanceof ViewGroup)((ViewGroup)v.getParent()).removeView(v);root.setVisibility(View.VISIBLE);WebChromeClient.CustomViewCallback cb=videoCallback;videoCallback=null;if(cb!=null)cb.onCustomViewHidden();focusContent();}
 @Override public void onBackPressed(){if(fullVideo!=null){leaveVideo();return;}if(vaultDialog!=null){vaultDialog.dialog.dismiss();return;}hideKeyboard();if(tab().view!=null&&tab().view.canGoBack())tab().view.goBack();else if(!tab().url.isEmpty())goHome();else super.onBackPressed();}
 @Override public boolean onKeyDown(int key,KeyEvent e){if(key==KeyEvent.KEYCODE_MENU){if(fullVideo!=null)leaveVideo();address.requestFocus();address.selectAll();return true;}
 if(fullVideo==null&&(key==KeyEvent.KEYCODE_CHANNEL_UP||key==KeyEvent.KEYCODE_CHANNEL_DOWN)){select((active+tabs.size()+(key==KeyEvent.KEYCODE_CHANNEL_UP?1:-1))%tabs.size());focusContent();return true;}return super.onKeyDown(key,e);}
 @Override public void onConfigurationChanged(Configuration c){super.onConfigurationChanged(c);if(fullVideo==null)rebuild();}
 @Override protected void onStop(){super.onStop();if(vaultDialog!=null)vaultDialog.dialog.dismiss();for(Tab t:tabs)if(t.view!=null)t.view.onPause();}
 @Override protected void onStart(){super.onStart();if(!tabs.isEmpty()&&tab().view!=null)tab().view.onResume();}
 @Override protected void onDestroy(){timer.removeCallbacksAndMessages(null);if(vaultDialog!=null)vaultDialog.dialog.dismiss();for(Tab t:tabs)if(t.view!=null)t.view.destroy();worker.shutdown();super.onDestroy();}
 private void loadWallpaper(){try{File f=new File(getFilesDir(),"wallpaper.png");wallpaper=f.exists()?BitmapFactory.decodeFile(f.getPath()):null;}catch(Exception e){wallpaper=null;}}

 private void setLanguage(String l,Dialog d){language=l;prefs.edit().putString("lang",l).apply();d.dismiss();rebuild();showSettings();}
 private void rebuild(){if(tab().view!=null&&tab().view.getParent()!=null)((android.view.ViewGroup)tab().view.getParent()).removeView(tab().view);makeChrome();select(active);focusContent();}
 @Override protected void onActivityResult(int request,int result,Intent data){super.onActivityResult(request,result,data);if(request==41&&result==RESULT_OK&&data!=null&&data.getData()!=null){Uri uri=data.getData();worker.execute(()->{try{
 BitmapFactory.Options opts=new BitmapFactory.Options();opts.inJustDecodeBounds=true;try(InputStream in=getContentResolver().openInputStream(uri)){BitmapFactory.decodeStream(in,null,opts);}if(opts.outWidth<1||opts.outHeight<1)throw new IOException();opts.inSampleSize=Math.max(1,Math.max(opts.outWidth/1920,opts.outHeight/1080));opts.inJustDecodeBounds=false;Bitmap im;try(InputStream in=getContentResolver().openInputStream(uri)){im=BitmapFactory.decodeStream(in,null,opts);}if(im==null)throw new IOException();File tmp=new File(getFilesDir(),"wallpaper.tmp");try(OutputStream out=new FileOutputStream(tmp)){if(!im.compress(Bitmap.CompressFormat.PNG,90,out))throw new IOException();}if(!tmp.renameTo(new File(getFilesDir(),"wallpaper.png")))throw new IOException();runOnUiThread(()->{loadWallpaper();rebuild();});}catch(Exception e){runOnUiThread(()->toast(tr("Не удалось открыть картинку","Cannot open image")));}});}else if(request==42){if(getPackageManager().canRequestPackageInstalls()&&updateAvailable)stageUpdate();}}
 private void showVault(){if(vaultDialog!=null)return;vaultDialog=new VaultDialog();vaultDialog.show();}
 private String vaultPath(){return new File(getFilesDir(),"rusty").getAbsolutePath();}
 private JSONObject vault(String cmd,String p){try{return new JSONObject(nativeVault(vaultPath(),cmd,p));}catch(Exception e){JSONObject o=new JSONObject();try{o.put("error","storage");}catch(Exception ignored){}return o;}}
 private final class VaultDialog{
  final Dialog dialog=new Dialog(MainActivity.this);final LinearLayout body=col();final ArrayList<EditText> fields=new ArrayList<>();boolean closed=false;
  final Runnable lock=()->{if(!closed)dialog.dismiss();}; TextView error;
  void show(){place(dialog,body,425);dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);dialog.setOnDismissListener(d->{closed=true;timer.removeCallbacks(lock);clear();vault("lock","");vaultDialog=null;});render(vault("status",""));dialog.show();bump();}
  void bump(){timer.removeCallbacks(lock);timer.postDelayed(lock,300_000);}
  void clear(){for(EditText e:fields)e.setText("");fields.clear();body.removeAllViews();}
  EditText input(String label,String current,boolean secret){body.addView(label(label,13,MUTED));EditText e=field(label,secret);e.setText(current);e.setOnFocusChangeListener((w,f)->{if(f)bump();});e.setOnClickListener(v->keyboard(e));fields.add(e);body.addView(e,new LinearLayout.LayoutParams(-1,dp(43)));gap(body,6);return e;}
  void action(String label,Runnable task,boolean primary){body.addView(button(label,label,()->{bump();task.run();},primary),new LinearLayout.LayoutParams(-1,dp(40)));gap(body,5);}
  String message(String c){switch(c){case "weak":return tr("Минимум 12 символов. Используй уникальный длинный пароль.","Use a unique password of at least 12 characters.");case "mismatch":return tr("Пароли не совпадают.","Passwords do not match.");case "wrong":return tr("Неверный пароль или хранилище повреждено.","Wrong password or damaged vault.");case "corrupt":return tr("Файл повреждён; не перезаписывается.","Vault damaged; not overwritten.");case "busy":return tr("Хранилище уже открыто.","Vault already open.");case "invalid":return tr("Укажите название и проверьте длину полей.","Enter a title and check field lengths.");default:return tr("Не удалось открыть или сохранить данные.","Could not open or save data.");}}
  void render(JSONObject data){if(closed)return;if(data.has("error")){if(error!=null)error.setText(message(data.optString("error")));return;}clear();String mode=data.optString("mode");body.addView(label(tr("Пароли Rusty","Rusty passwords"),20,FG));gap(body,10);
   error=label("",13,0xffff9980);
   if(mode.equals("create")||mode.equals("unlock")){
    boolean create=mode.equals("create");body.addView(label(create?tr("Создайте мастер-пароль: от 12 символов. Восстановить его невозможно.","Create a master password (12+ characters). It cannot be recovered."):tr("Хранилище заблокировано.","Vault locked."),14,MUTED));gap(body,8);
    EditText p=input(tr("Мастер-пароль","Master password"),"",true),c=create?input(tr("Повторите пароль","Confirm password"),"",true):null;
    action(create?tr("Создать","Create"):tr("Открыть","Unlock"),()->{
      JSONObject request=new JSONObject();try{request.put("password",p.getText().toString());request.put("confirm",c==null?"":c.getText().toString());}catch(Exception ignored){}
      p.setText("");if(c!=null)c.setText("");hideKeyboard();error.setText(tr("Открываю…","Opening…"));
      for(int i=0;i<body.getChildCount();i++)body.getChildAt(i).setEnabled(false);
      worker.execute(()->{JSONObject result=vault("unlock",request.toString());runOnUiThread(()->{if(closed){vault("lock","");return;}for(int i=0;i<body.getChildCount();i++)body.getChildAt(i).setEnabled(true);render(result);});});
    },true);action(tr("Закрыть","Close"),dialog::dismiss,false);
   }else if(mode.equals("list")){
    body.addView(label(tr("Локальное зашифрованное хранилище","Local encrypted vault"),13,MUTED));gap(body,8);
    action(tr("+ Добавить запись","+ Add entry"),()->edit(null,new JSONObject()),true);JSONArray list=data.optJSONArray("titles");if(list==null||list.length()==0)body.addView(label(tr("Пока нет записей","No entries yet"),14,MUTED));
    if(list!=null)for(int i=0;i<list.length();i++){final int index=i;LinearLayout r=row();Button name=button(list.optString(i),list.optString(i),()->render(vault("get",String.valueOf(index))),false);name.setSingleLine(true);name.setEllipsize(android.text.TextUtils.TruncateAt.END);r.addView(name,new LinearLayout.LayoutParams(0,dp(41),1));gap(r,5);r.addView(button(tr("Удалить","Delete"),tr("Удалить","Delete"),()->new AlertDialog.Builder(MainActivity.this).setTitle(tr("Удалить запись?","Delete entry?")).setPositiveButton(tr("Удалить","Delete"),(d,w)->render(vault("delete",String.valueOf(index)))).setNegativeButton(tr("Отмена","Cancel"),null).show(),false),new LinearLayout.LayoutParams(-2,dp(41)));body.addView(r);gap(body,4);}
    action(tr("Заблокировать","Lock"),()->render(vault("lock","")),false);action(tr("Закрыть","Close"),dialog::dismiss,false);
   }else if(mode.equals("edit")){edit(data.optInt("index"),data.optJSONObject("entry"));return;}
   body.addView(error);bump();
  }
  void edit(Integer index,JSONObject entry){clear();body.addView(label(index==null?tr("Новая запись","New entry"):tr("Редактировать запись","Edit entry"),20,FG));gap(body,10);
   String[] keys={"title","site","email","login","password","notes"};
   String[] names={tr("Название","Title"),tr("Сайт","Website"),tr("Электронная почта","Email"),tr("Логин","Username"),tr("Пароль","Password"),tr("Другие данные / заметка","Other data / note")};
   EditText[] values=new EditText[keys.length];for(int i=0;i<keys.length;i++)values[i]=input(names[i],entry==null?"":entry.optString(keys[i]),i>=4);
   CheckBox reveal=new CheckBox(MainActivity.this);font(reveal,14);reveal.setTextColor(FG);reveal.setText(tr("Показать пароль и заметку","Show password and note"));reveal.setOnCheckedChangeListener((b,x)->{for(int i=4;i<6;i++)values[i].setInputType(InputType.TYPE_CLASS_TEXT|(x?InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD:InputType.TYPE_TEXT_VARIATION_PASSWORD));});body.addView(reveal);
   error=label("",13,0xffff9980);action(tr("Сохранить","Save"),()->{try{JSONObject e=new JSONObject();for(int i=0;i<keys.length;i++)e.put(keys[i],values[i].getText().toString());JSONObject request=new JSONObject().put("index",index==null?JSONObject.NULL:index).put("entry",e);hideKeyboard();render(vault("put",request.toString()));}catch(Exception ignored){}},true);action(tr("Назад","Back"),()->render(vault("status","")),false);action(tr("Заблокировать","Lock"),()->render(vault("lock","")),false);body.addView(error);bump();
  }
 }
 private static String hash(File f)throws Exception{MessageDigest d=MessageDigest.getInstance("SHA-256");try(InputStream in=new FileInputStream(f)){byte[] b=new byte[32768];for(int n;(n=in.read(b))!=-1;)d.update(b,0,n);}return hex(d.digest());}
 private static String hex(byte[] bytes){StringBuilder s=new StringBuilder();for(byte b:bytes)s.append(String.format(Locale.ROOT,"%02x",b&255));return s.toString();}
 private static int versionCode(String v){if(!v.matches("[0-9]{1,3}\\.[0-9]{1,2}\\.[0-9]{1,2}"))return -1;String[] a=v.split("\\.");return Integer.parseInt(a[0])*10000+Integer.parseInt(a[1])*100+Integer.parseInt(a[2]);}
 private static InputStream https(String url)throws Exception{URL u=new URL(url);for(int i=0;i<6;i++){if(!u.getProtocol().equals("https"))throw new IOException("HTTPS required");URLConnection raw=u.openConnection();HttpURLConnection c=(HttpURLConnection)raw;c.setInstanceFollowRedirects(false);c.setConnectTimeout(12000);c.setReadTimeout(20000);c.setRequestProperty("User-Agent","Rusty-Android/"+VERSION);int code=c.getResponseCode();if(code>=300&&code<400){String location=c.getHeaderField("Location");c.disconnect();if(location==null)throw new IOException();u=new URL(u,location);continue;}if(code!=200){c.disconnect();throw new IOException("HTTP "+code);}return new FilterInputStream(c.getInputStream()){@Override public void close()throws IOException{super.close();c.disconnect();}};}throw new IOException("redirect limit");}
 private void checkUpdate(boolean manual){if(updateChecking)return;updateChecking=true;if(manual)toast(tr("Проверяю GitHub…","Checking GitHub…"));worker.execute(()->{String v="",h="";boolean ok=false;try(InputStream in=https(ROOT+"latest-android.txt")){ByteArrayOutputStream data=new ByteArrayOutputStream();byte[] b=new byte[1024];for(int n;(n=in.read(b))!=-1;){if(data.size()+n>4096)throw new IOException();data.write(b,0,n);}String[] parts=data.toString("UTF-8").trim().split("\\s+");if(parts.length!=2||versionCode(parts[0])<0||!parts[1].matches("[0-9a-f]{64}"))throw new IOException();v=parts[0];h=parts[1];ok=true;}catch(Exception ignored){}final String ver=v,dig=h;final boolean result=ok;runOnUiThread(()->{updateChecking=false;if(!result){if(manual)toast(tr("Не удалось проверить обновление","Update check failed"));return;}updateAvailable=versionCode(ver)>versionCode(VERSION);offerVersion=ver;offerHash=dig;if(updateAvailable&&(manual||!updatePrompted)&&!isFinishing()){updatePrompted=true;new AlertDialog.Builder(this).setTitle("Rusty "+ver).setMessage(tr("Доступна новая версия. Скачать и установить?","A new version is available. Download and install?")).setPositiveButton(tr("Установить","Install"),(d,i)->{if(!getPackageManager().canRequestPackageInstalls()){try{startActivityForResult(new Intent(android.provider.Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,Uri.parse("package:"+PACKAGE)),42);}catch(Exception e){toast(tr("Разрешите установку приложений в Android","Allow app installs in Android settings"));}}else stageUpdate();}).setNegativeButton(tr("Позже","Later"),null).show();}else if(manual)toast(tr("Установлена последняя версия","Latest version installed"));});});}
 private void stageUpdate(){if(!updateAvailable)return;String ver=offerVersion,dig=offerHash;toast(tr("Скачиваю обновление…","Downloading update…"));worker.execute(()->{File apk=new File(getCacheDir(),"rusty-update.apk");try(InputStream in=https(ROOT+"rusty-"+ver+"-android.apk");OutputStream out=new FileOutputStream(apk)){byte[] b=new byte[32768];long total=0;for(int n;(n=in.read(b))!=-1;){total+=n;if(total>100*1024*1024L)throw new IOException();out.write(b,0,n);}}catch(Exception e){apk.delete();runOnUiThread(()->toast(tr("Ошибка скачивания","Download failed")));return;}
  try{if(!hash(apk).equals(dig))throw new SecurityException();PackageInfo info=getPackageManager().getPackageArchiveInfo(apk.getPath(),Build.VERSION.SDK_INT>=28?PackageManager.GET_SIGNING_CERTIFICATES:PackageManager.GET_SIGNATURES);if(info==null||!PACKAGE.equals(info.packageName)||!ver.equals(info.versionName))throw new SecurityException();android.content.pm.Signature[] sig=Build.VERSION.SDK_INT>=28?info.signingInfo.getApkContentsSigners():info.signatures;if(sig==null||sig.length!=1||!hex(MessageDigest.getInstance("SHA-256").digest(sig[0].toByteArray())).equals(CERT))throw new SecurityException();
   PackageInstaller installer=getPackageManager().getPackageInstaller();PackageInstaller.SessionParams params=new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);params.setAppPackageName(PACKAGE);if(Build.VERSION.SDK_INT>=31)params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED);int id=installer.createSession(params);try(PackageInstaller.Session session=installer.openSession(id);InputStream in=new FileInputStream(apk);OutputStream out=session.openWrite("base.apk",0,apk.length())){byte[] b=new byte[32768];for(int n;(n=in.read(b))!=-1;)out.write(b,0,n);session.fsync(out);out.close();Intent cb=new Intent(this,InstallReceiver.class);PendingIntent p=PendingIntent.getBroadcast(this,id,cb,PendingIntent.FLAG_UPDATE_CURRENT|(Build.VERSION.SDK_INT>=31?PendingIntent.FLAG_MUTABLE:0));session.commit(p.getIntentSender());}
  }catch(Exception e){runOnUiThread(()->toast(tr("Обновление не прошло проверку","Update verification failed")));}finally{apk.delete();}});}
}

