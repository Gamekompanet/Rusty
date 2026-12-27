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
 static final String VERSION="0.6.5", PACKAGE="com.gamekompanet.rusty";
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
 private final ArrayList<String> bookmarks=new ArrayList<>();
 private final ArrayList<Long> downloads=new ArrayList<>();
 private int dp(float v){return Math.round(v*getResources().getDisplayMetrics().density);}
 private String tr(String ru,String en){return language.equals("en")?en:ru;}
 private final class Tab {final int id=nextId++; WebView view;String url="",title=""; boolean loading=false; }
 @Override public void onCreate(Bundle state){
  super.onCreate(state);getWindow().setFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN,WindowManager.LayoutParams.FLAG_FULLSCREEN);
  getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
  prefs=getSharedPreferences("rusty",MODE_PRIVATE);accent=prefs.getInt("accent",0xffff935e);language=prefs.getString("lang","ru");
  loadStrings("bookmarks",bookmarks);try{JSONArray a=new JSONArray(prefs.getString("downloads","[]"));for(int i=0;i<a.length();i++)downloads.add(a.getLong(i));}catch(Exception ignored){}
  loadWallpaper();tabs.add(new Tab());makeChrome();select(0);toolbar.getChildAt(6).requestFocus();
  periodicCheck=()->{if(prefs.getBoolean("autoUpdate",true))checkUpdate(false);timer.postDelayed(periodicCheck,6*60*60*1000L);};timer.postDelayed(periodicCheck,3000);
 }
 private void loadStrings(String key,List<String> dest){try{JSONArray a=new JSONArray(prefs.getString(key,"[]"));for(int i=0;i<a.length();i++)dest.add(a.getString(i));}catch(Exception ignored){}}
 private GradientDrawable rounded(int c,int radius,int border){GradientDrawable d=new GradientDrawable();d.setColor(c);d.setCornerRadius(dp(radius));if(border!=0)d.setStroke(dp(1.2f),border);return d;}
 private android.content.res.ColorStateList tint(int normal,int focused){return new android.content.res.ColorStateList(new int[][]{new int[]{android.R.attr.state_focused},new int[]{}},new int[]{focused,normal});}
 private android.graphics.drawable.StateListDrawable bg(int normal,boolean primary){android.graphics.drawable.StateListDrawable d=new android.graphics.drawable.StateListDrawable();d.addState(new int[]{android.R.attr.state_focused},rounded(primary?accent:0xff414450,9,accent));d.addState(new int[]{android.R.attr.state_pressed},rounded(0xff4a4b58,9,accent));d.addState(new int[]{},rounded(primary?accent:normal,9,0));return d;}
 private Button button(String text,String label,Runnable run,boolean primary){Button b=new Button(this);b.setText(text);b.setContentDescription(label);b.setAllCaps(false);b.setTextColor(primary?Color.BLACK:FG);b.setTextSize(15);b.setPadding(dp(9),0,dp(9),0);b.setMinWidth(0);b.setMinimumWidth(0);b.setMinHeight(0);b.setMinimumHeight(0);b.setBackground(bg(CARD,primary));b.setFocusable(true);b.setOnClickListener(v->run.run());return b;}
 private TextView label(String t,int size,int color){TextView v=new TextView(this);v.setText(t);v.setTextSize(size);v.setTextColor(color);return v;}
 private LinearLayout col(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.VERTICAL);return l;}
 private LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.HORIZONTAL);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
 private void gap(LinearLayout l,int n){View v=new View(this);l.addView(v,new LinearLayout.LayoutParams(l.getOrientation()==LinearLayout.VERTICAL?1:dp(n),l.getOrientation()==LinearLayout.VERTICAL?dp(n):1));}
 private void addButton(LinearLayout l,String text,String label,Runnable f,boolean primary,int width){l.addView(button(text,label,f,primary),new LinearLayout.LayoutParams(width==0?LinearLayout.LayoutParams.WRAP_CONTENT:dp(width),dp(40)));gap(l,4);}
 private EditText field(String hint,boolean secret){EditText e=new EditText(this);e.setSingleLine(true);e.setTextColor(FG);e.setHintTextColor(MUTED);e.setHint(hint);e.setTextSize(15);e.setContentDescription(hint);e.setPadding(dp(12),0,dp(12),0);e.setBackground(bg(0xff242630,false));e.setInputType(secret?InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD:InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);e.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);return e;}
 private void keyboard(EditText e){e.requestFocus();((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).showSoftInput(e,InputMethodManager.SHOW_IMPLICIT);}
 private void hideKeyboard(){View v=getCurrentFocus();if(v!=null)((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(v.getWindowToken(),0);}
 private void makeChrome(){
  root=col();root.setBackgroundColor(BG);toolbar=row();toolbar.setPadding(dp(8),dp(5),dp(8),dp(5));toolbar.setBackgroundColor(BAR);root.addView(toolbar,new LinearLayout.LayoutParams(-1,dp(52)));
  back=button("←",tr("Назад","Back"),()->{Tab t=tab();if(t.view!=null&&t.view.canGoBack())t.view.goBack();else goHome();},false);
  forward=button("→",tr("Вперёд","Forward"),()->{if(tab().view!=null&&tab().view.canGoForward())tab().view.goForward();},false);
  int buttonWidth=getResources().getConfiguration().screenWidthDp<700?32:42;
  toolbar.addView(back,new LinearLayout.LayoutParams(dp(buttonWidth),dp(40)));gap(toolbar,3);toolbar.addView(forward,new LinearLayout.LayoutParams(dp(buttonWidth),dp(40)));gap(toolbar,3);
  addButton(toolbar,"↻",tr("Обновить","Reload"),()->{if(tab().view!=null)tab().view.reload();},false,buttonWidth);
  addButton(toolbar,"⌂",tr("Главная","Home"),this::goHome,false,buttonWidth);
  address=field(tr("Поиск или адрес сайта","Search or enter an address"),false);address.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);address.setImeOptions(EditorInfo.IME_ACTION_GO);address.setSelectAllOnFocus(true);address.setOnEditorActionListener((t,id,event)->{if(id==EditorInfo.IME_ACTION_GO||id==EditorInfo.IME_ACTION_SEARCH||(event!=null&&event.getKeyCode()==KeyEvent.KEYCODE_ENTER)){go(address.getText().toString());return true;}return false;});address.setOnClickListener(v->keyboard(address));toolbar.addView(address,new LinearLayout.LayoutParams(0,dp(40),1));gap(toolbar,4);
  star=button("☆",tr("Закладка","Bookmark"),this::toggleBookmark,false);toolbar.addView(star,new LinearLayout.LayoutParams(dp(buttonWidth),dp(40)));gap(toolbar,3);
  addButton(toolbar,"↓",tr("Загрузки","Downloads"),this::showDownloads,false,buttonWidth);
  addButton(toolbar,"🔑",tr("Пароли","Passwords"),this::showVault,false,buttonWidth);
  addButton(toolbar,"⚙",tr("Настройки","Settings"),this::showSettings,false,buttonWidth);
  addButton(toolbar,"+",tr("Новая вкладка","New tab"),()->newTab(""),true,buttonWidth);
  HorizontalScrollView hs=new HorizontalScrollView(this);hs.setHorizontalScrollBarEnabled(false);tabsRow=row();tabsRow.setPadding(dp(5),dp(2),dp(5),dp(2));hs.addView(tabsRow);root.addView(hs,new LinearLayout.LayoutParams(-1,dp(42)));
  content=new FrameLayout(this);root.addView(content,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);renderTabs();
 }
 private Tab tab(){return tabs.get(active);}
 private void renderTabs(){tabsRow.removeAllViews();for(int i=0;i<tabs.size();i++){final int index=i;Tab t=tabs.get(i);LinearLayout item=row();item.setBackground(rounded(index==active?CARD:BG,9,index==active?accent:0));Button name=button(t.title.isEmpty()?tr("Новая вкладка","New tab"):t.title,tr("Вкладка","Tab")+" "+(i+1),()->select(index),false);name.setSingleLine(true);name.setEllipsize(android.text.TextUtils.TruncateAt.END);item.addView(name,new LinearLayout.LayoutParams(dp(145),dp(35)));item.addView(button("×",tr("Закрыть вкладку","Close tab"),()->closeTab(index),false),new LinearLayout.LayoutParams(dp(32),dp(35)));tabsRow.addView(item);gap(tabsRow,4);}}
 private void sync(){Tab t=tab();if(!address.hasFocus()||suppressAddress){address.setText(t.url);}star.setText(bookmarks.contains(t.url)?"★":"☆");back.setEnabled(!t.url.isEmpty());forward.setEnabled(t.view!=null&&t.view.canGoForward());}
 private void updateTitle(Tab t){if(t==tab()){boolean focused=address.hasFocus();if(!focused)sync();}int index=tabs.indexOf(t);if(index>=0&&tabsRow.getChildAt(index*2) instanceof LinearLayout){LinearLayout item=(LinearLayout)tabsRow.getChildAt(index*2);((Button)item.getChildAt(0)).setText(t.title.isEmpty()?tr("Новая вкладка","New tab"):t.title);}}
 private void select(int i){if(i<0||i>=tabs.size())return;hideKeyboard();if(!tabs.isEmpty()&&active<tabs.size()&&tabs.get(active).view!=null)tabs.get(active).view.onPause();active=i;content.removeAllViews();Tab t=tab();if(t.url.isEmpty()||t.view==null)showHome();else{if(t.view.getParent()!=null)((android.view.ViewGroup)t.view.getParent()).removeView(t.view);content.addView(t.view,new FrameLayout.LayoutParams(-1,-1));t.view.onResume();}suppressAddress=true;sync();suppressAddress=false;renderTabs();}
 private void newTab(String u){if(tabs.size()>=16){toast(tr("Открыто слишком много вкладок","Too many tabs"));return;}tabs.add(new Tab());select(tabs.size()-1);if(!u.isEmpty())go(u);}
 private void closeTab(int i){if(i<0||i>=tabs.size())return;Tab t=tabs.remove(i);if(t.view!=null){if(t.view.getParent()!=null)((android.view.ViewGroup)t.view.getParent()).removeView(t.view);t.view.stopLoading();t.view.destroy();}if(tabs.isEmpty())tabs.add(new Tab());if(i<active)active--;else if(i==active)active=Math.min(active,tabs.size()-1);select(active);}
 private void goHome(){Tab t=tab();if(t.view!=null){content.removeAllViews();t.view.stopLoading();t.view.destroy();t.view=null;}t.title="";t.url="";select(active);}
 private boolean web(String u){return u!=null&&(u.startsWith("https://")||u.startsWith("http://"));}
 private void go(String input){String u=nativeTarget(input);if(u==null||u.isEmpty()){goHome();return;}if(!web(u)){toast(tr("Неподдерживаемый адрес","Unsupported address"));return;}hideKeyboard();Tab t=tab();t.url=u;t.title=u;try{if(t.view==null)t.view=createWeb(t);select(active);t.view.loadUrl(u);t.view.requestFocus();}catch(Exception e){toast(tr("Не удалось открыть WebView","Unable to open WebView"));goHome();}}
 @SuppressWarnings("SetJavaScriptEnabled") private WebView createWeb(Tab t){
  WebView w=new WebView(this);w.setBackgroundColor(BG);w.setFocusable(true);w.setFocusableInTouchMode(true);WebSettings s=w.getSettings();s.setJavaScriptEnabled(true);s.setDomStorageEnabled(true);s.setAllowFileAccess(false);s.setAllowContentAccess(false);s.setAllowFileAccessFromFileURLs(false);s.setAllowUniversalAccessFromFileURLs(false);s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);s.setMediaPlaybackRequiresUserGesture(true);s.setBuiltInZoomControls(true);s.setDisplayZoomControls(false);s.setUseWideViewPort(true);s.setLoadWithOverviewMode(true);s.setSaveFormData(false);s.setJavaScriptCanOpenWindowsAutomatically(false);if(Build.VERSION.SDK_INT>=26)s.setSafeBrowsingEnabled(true);
  CookieManager.getInstance().setAcceptCookie(true);CookieManager.getInstance().setAcceptThirdPartyCookies(w,false);
  w.setWebViewClient(new WebViewClient(){
   @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest r){return !web(r.getUrl().toString());}
   @Override public void onPageStarted(WebView v,String u,Bitmap b){if(web(u)){t.url=u;t.loading=true;updateTitle(t);}}
   @Override public void onPageFinished(WebView v,String u){if(web(u)){t.url=u;t.loading=false;updateTitle(t);}}
   @Override public void onReceivedError(WebView v,WebResourceRequest req,WebResourceError err){if(req.isForMainFrame())toast(tr("Не удалось загрузить страницу","Page failed to load"));}
  });
  w.setWebChromeClient(new WebChromeClient(){@Override public void onReceivedTitle(WebView v,String title){t.title=title==null?"":title;updateTitle(t);}});
  w.setDownloadListener((u,agent,disposition,mime,length)->{if(!web(u))return;new AlertDialog.Builder(this).setTitle(tr("Скачать файл?","Download file?")).setMessage(URLUtil.guessFileName(u,disposition,mime)).setPositiveButton(tr("Скачать","Download"),(d,x)->download(u,agent,disposition,mime)).setNegativeButton(tr("Отмена","Cancel"),null).show();});
  return w;
 }
 private final class Landscape extends View{
  Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);Landscape(){super(MainActivity.this);}
  @Override protected void onDraw(Canvas c){float w=getWidth(),h=getHeight();if(wallpaper!=null){float scale=Math.max(w/wallpaper.getWidth(),h/wallpaper.getHeight());float bw=wallpaper.getWidth()*scale,bh=wallpaper.getHeight()*scale;c.drawBitmap(wallpaper,null,new RectF((w-bw)/2,(h-bh)/2,(w+bw)/2,(h+bh)/2),p);p.setColor(0x430f1018);c.drawRect(0,0,w,h,p);return;}p.setShader(new LinearGradient(0,0,0,h,new int[]{0xff12131a,0xff302637,0xff784133},new float[]{0,.70f,1},Shader.TileMode.CLAMP));c.drawRect(0,0,w,h,p);p.setShader(null);p.setColor(0x20ff9562);c.drawCircle(w*.757f,h*.84f,w*.085f,p);p.setShader(new LinearGradient(0,h*.72f,0,h*.95f,0xffffbf81,0xfffb895d,Shader.TileMode.CLAMP));c.drawCircle(w*.757f,h*.84f,w*.07f,p);p.setShader(null);hill(c,w,h,0xff603e47,new float[]{0,.87f,.13f,.80f,.24f,.89f,.34f,.82f,.50f,.94f,.63f,.85f,.76f,.91f,.89f,.82f,1,.87f});hill(c,w,h,0xff362d40,new float[]{0,.90f,.17f,.86f,.31f,.96f,.45f,.90f,.58f,.95f,.71f,.88f,.84f,.92f,1,.81f});hill(c,w,h,0xff211f2c,new float[]{0,.77f,.10f,.84f,.22f,.90f,.37f,.94f,.45f,.98f,.56f,.92f,.65f,.96f,.82f,.88f,1,.84f});hill(c,w,h,0xff14151d,new float[]{0,.89f,.14f,.95f,.29f,.96f,.45f,1,.67f,.97f,.81f,.94f,1,.88f});}
  private void hill(Canvas c,float w,float h,int color,float[] coords){Path path=new Path();path.moveTo(coords[0]*w,coords[1]*h);for(int i=2;i<coords.length;i+=2)path.lineTo(coords[i]*w,coords[i+1]*h);path.lineTo(w,h);path.lineTo(0,h);path.close();p.setColor(color);c.drawPath(path,p);}
 }
 private void showHome(){content.addView(new Landscape(),new FrameLayout.LayoutParams(-1,-1));ScrollView sc=new ScrollView(this);sc.setFillViewport(true);sc.setVerticalScrollBarEnabled(false);LinearLayout center=col();center.setGravity(Gravity.CENTER);center.setPadding(dp(20),dp(18),dp(20),dp(18));sc.addView(center,new ScrollView.LayoutParams(-1,-1));content.addView(sc,new FrameLayout.LayoutParams(-1,-1));
  LinearLayout logo=row();TextView name=label("rusty",56,FG);name.setTypeface(null,Typeface.BOLD);TextView dot=label(".",56,accent);dot.setTypeface(null,Typeface.BOLD);logo.addView(name);logo.addView(dot);center.addView(logo);gap(center,18);
  LinearLayout search=row();EditText query=field(tr("Поиск в DuckDuckGo или адрес сайта","Search DuckDuckGo or enter URL"),false);query.setImeOptions(EditorInfo.IME_ACTION_GO);query.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);query.setOnClickListener(v->keyboard(query));query.setOnEditorActionListener((t,a,e)->{if(a==EditorInfo.IME_ACTION_GO||a==EditorInfo.IME_ACTION_SEARCH||(e!=null&&e.getKeyCode()==KeyEvent.KEYCODE_ENTER)){go(query.getText().toString());return true;}return false;});search.addView(query,new LinearLayout.LayoutParams(0,dp(49),1));gap(search,6);search.addView(button("→",tr("Открыть","Go"),()->go(query.getText().toString()),true),new LinearLayout.LayoutParams(dp(48),dp(49)));center.addView(search,new LinearLayout.LayoutParams(Math.min(dp(490),getResources().getDisplayMetrics().widthPixels-dp(40)),dp(49)));gap(center,14);
  LinearLayout quick=row();for(String[] x:new String[][]{{"▶ YouTube","https://www.youtube.com/"},{"‹› GitHub","https://github.com/"},{"◇ Modrinth","https://modrinth.com/"},{"△ ArchWiki","https://wiki.archlinux.org/"}})addButton(quick,x[0],x[0],()->go(x[1]),false,0);center.addView(quick);gap(center,12);center.addView(button(tr("Закладки","Bookmarks")+" · "+bookmarks.size(),tr("Закладки","Bookmarks"),this::showBookmarks,false));}
 private void toggleBookmark(){String u=tab().url;if(!web(u))return;if(bookmarks.contains(u))bookmarks.remove(u);else bookmarks.add(u);prefs.edit().putString("bookmarks",new JSONArray(bookmarks).toString()).apply();sync();toast(tr("Закладки обновлены","Bookmarks updated"));}
 private void showBookmarks(){if(bookmarks.isEmpty()){new AlertDialog.Builder(this).setTitle(tr("Закладки","Bookmarks")).setMessage(tr("Пока нет закладок","No bookmarks yet")).setPositiveButton("OK",null).show();return;}String[] a=bookmarks.toArray(new String[0]);new AlertDialog.Builder(this).setTitle(tr("Закладки","Bookmarks")).setItems(a,(d,i)->go(a[i])).setNegativeButton(tr("Закрыть","Close"),null).show();}
 private void download(String u,String agent,String disposition,String mime){try{
  DownloadManager.Request r=new DownloadManager.Request(Uri.parse(u));String name=URLUtil.guessFileName(u,disposition,mime).replaceAll("[/\\\\]","_");r.setTitle(name);r.setMimeType(mime);r.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);r.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,name);if(agent!=null)r.addRequestHeader("User-Agent",agent);String cookie=CookieManager.getInstance().getCookie(u);if(cookie!=null)r.addRequestHeader("Cookie",cookie);long id=((DownloadManager)getSystemService(DOWNLOAD_SERVICE)).enqueue(r);downloads.add(id);prefs.edit().putString("downloads",new JSONArray(downloads).toString()).apply();toast(tr("Загрузка началась","Download started"));
 }catch(Exception e){toast(tr("Не удалось скачать файл","Download failed"));}}
 private void showDownloads(){DownloadManager dm=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);ArrayList<Long> ids=new ArrayList<>();ArrayList<String> names=new ArrayList<>();
  for(long id:downloads){try(Cursor c=dm.query(new DownloadManager.Query().setFilterById(id))){if(c.moveToFirst()){int status=c.getInt(c.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));String name=c.getString(c.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE));String suffix=status==DownloadManager.STATUS_SUCCESSFUL?tr("Готово","Complete"):status==DownloadManager.STATUS_FAILED?tr("Ошибка","Failed"):tr("Загрузка","Downloading");ids.add(id);names.add(name+" · "+suffix);}}catch(Exception ignored){}}
  new AlertDialog.Builder(this).setTitle(tr("Загрузки","Downloads")).setItems(names.toArray(new String[0]),(d,i)->{Uri u=dm.getUriForDownloadedFile(ids.get(i));if(u!=null){try{Intent open=new Intent(Intent.ACTION_VIEW).setDataAndType(u,dm.getMimeTypeForDownloadedFile(ids.get(i))).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);startActivity(open);}catch(Exception e){toast(tr("Нет приложения для файла","No app for this file"));}}else toast(tr("Файл ещё не готов","File not ready"));}).setMessage(names.isEmpty()?tr("Нет загрузок","No downloads"):null).setNegativeButton(tr("Закрыть","Close"),null).show();
 }
 private void toast(String t){Toast.makeText(this,t,Toast.LENGTH_SHORT).show();}
 @Override public void onBackPressed(){if(vaultDialog!=null){vaultDialog.dialog.dismiss();return;}hideKeyboard();if(tab().view!=null&&tab().view.canGoBack())tab().view.goBack();else if(!tab().url.isEmpty())goHome();else super.onBackPressed();}
 @Override public boolean onKeyDown(int key,KeyEvent e){if(key==KeyEvent.KEYCODE_MENU){address.requestFocus();return true;}return super.onKeyDown(key,e);}
 @Override public void onConfigurationChanged(Configuration c){super.onConfigurationChanged(c);content.requestLayout();}
 @Override protected void onStop(){super.onStop();if(vaultDialog!=null)vaultDialog.dialog.dismiss();for(Tab t:tabs)if(t.view!=null)t.view.onPause();}
 @Override protected void onStart(){super.onStart();if(!tabs.isEmpty()&&tab().view!=null)tab().view.onResume();}
 @Override protected void onDestroy(){timer.removeCallbacksAndMessages(null);if(vaultDialog!=null)vaultDialog.dialog.dismiss();for(Tab t:tabs)if(t.view!=null)t.view.destroy();worker.shutdown();super.onDestroy();}
 private void loadWallpaper(){try{File f=new File(getFilesDir(),"wallpaper.png");wallpaper=f.exists()?BitmapFactory.decodeFile(f.getPath()):null;}catch(Exception e){wallpaper=null;}}
 private void showSettings(){LinearLayout box=col();box.setPadding(dp(20),dp(8),dp(20),dp(8));ScrollView sc=new ScrollView(this);sc.addView(box);AlertDialog dialog=new AlertDialog.Builder(this).setTitle(tr("Настройки","Settings")).setView(sc).setNegativeButton(tr("Закрыть","Close"),null).create();
  box.addView(label(tr("Язык интерфейса","Interface language"),16,FG));LinearLayout langs=row();addButton(langs,"Русский","Русский",()->setLanguage("ru",dialog),false,0);addButton(langs,"English","English",()->setLanguage("en",dialog),false,0);box.addView(langs);gap(box,12);
  box.addView(label(tr("Тема оформления","Appearance"),16,FG));LinearLayout colors=row();for(int c:new int[]{0xffff935e,0xff42a5f5,0xffa78bfa,0xff62d4a2,0xfff06470,0xffe9c46a}){Button b=button("●",String.format("#%06X",c&0xffffff),()->{accent=c;prefs.edit().putInt("accent",accent).apply();dialog.dismiss();rebuild();},false);b.setTextColor(c);colors.addView(b,new LinearLayout.LayoutParams(dp(43),dp(42)));gap(colors,4);}box.addView(colors);EditText hex=field("#RRGGBB",false);hex.setText(String.format("#%06X",accent&0xffffff));box.addView(hex,new LinearLayout.LayoutParams(-1,dp(44)));box.addView(button(tr("Применить цвет","Apply color"),tr("Применить цвет","Apply color"),()->{try{String s=hex.getText().toString().trim();if(!s.matches("#[0-9A-Fa-f]{6}"))throw new IllegalArgumentException();accent=Color.parseColor(s);prefs.edit().putInt("accent",accent).apply();dialog.dismiss();rebuild();}catch(Exception e){toast("Введите #RRGGBB");}},true));gap(box,8);
  box.addView(button(tr("Выбрать обои","Choose wallpaper"),tr("Выбрать обои","Choose wallpaper"),()->{try{Intent i=new Intent(Intent.ACTION_OPEN_DOCUMENT);i.setType("image/*");i.addCategory(Intent.CATEGORY_OPENABLE);startActivityForResult(i,41);dialog.dismiss();}catch(Exception e){toast(tr("Нет файлового менеджера","No file picker"));}},false));
  box.addView(button(tr("Стандартные обои","Default wallpaper"),tr("Стандартные обои","Default wallpaper"),()->{new File(getFilesDir(),"wallpaper.png").delete();wallpaper=null;dialog.dismiss();rebuild();},false));gap(box,10);
  Switch auto=new Switch(this);auto.setText(tr("Автообновление","Automatic updates"));auto.setTextColor(FG);auto.setChecked(prefs.getBoolean("autoUpdate",true));auto.setOnCheckedChangeListener((b,x)->prefs.edit().putBoolean("autoUpdate",x).apply());box.addView(auto);box.addView(button(tr("Проверить обновления","Check updates"),tr("Проверить обновления","Check updates"),()->{dialog.dismiss();checkUpdate(true);},false));box.addView(label("Rusty "+VERSION+" · Android TV / GP OS",13,MUTED));dialog.show();
 }
 private void setLanguage(String l,Dialog d){language=l;prefs.edit().putString("lang",l).apply();d.dismiss();rebuild();}
 private void rebuild(){if(tab().view!=null&&tab().view.getParent()!=null)((android.view.ViewGroup)tab().view.getParent()).removeView(tab().view);makeChrome();select(active);}
 @Override protected void onActivityResult(int request,int result,Intent data){super.onActivityResult(request,result,data);if(request==41&&result==RESULT_OK&&data!=null&&data.getData()!=null){Uri uri=data.getData();worker.execute(()->{try{
 BitmapFactory.Options opts=new BitmapFactory.Options();opts.inJustDecodeBounds=true;try(InputStream in=getContentResolver().openInputStream(uri)){BitmapFactory.decodeStream(in,null,opts);}if(opts.outWidth<1||opts.outHeight<1)throw new IOException();opts.inSampleSize=Math.max(1,Math.max(opts.outWidth/1920,opts.outHeight/1080));opts.inJustDecodeBounds=false;Bitmap im;try(InputStream in=getContentResolver().openInputStream(uri)){im=BitmapFactory.decodeStream(in,null,opts);}if(im==null)throw new IOException();File tmp=new File(getFilesDir(),"wallpaper.tmp");try(OutputStream out=new FileOutputStream(tmp)){if(!im.compress(Bitmap.CompressFormat.PNG,90,out))throw new IOException();}if(!tmp.renameTo(new File(getFilesDir(),"wallpaper.png")))throw new IOException();runOnUiThread(()->{loadWallpaper();rebuild();});}catch(Exception e){runOnUiThread(()->toast(tr("Не удалось открыть картинку","Cannot open image")));}});}else if(request==42){if(getPackageManager().canRequestPackageInstalls()&&updateAvailable)stageUpdate();}}
 private void showVault(){if(vaultDialog!=null)return;vaultDialog=new VaultDialog();vaultDialog.show();}
 private String vaultPath(){return new File(getFilesDir(),"rusty").getAbsolutePath();}
 private JSONObject vault(String cmd,String p){try{return new JSONObject(nativeVault(vaultPath(),cmd,p));}catch(Exception e){JSONObject o=new JSONObject();try{o.put("error","storage");}catch(Exception ignored){}return o;}}
 private final class VaultDialog{
  final Dialog dialog=new Dialog(MainActivity.this);final LinearLayout body=col();final ArrayList<EditText> fields=new ArrayList<>();boolean closed=false;
  final Runnable lock=()->{if(!closed)dialog.dismiss();}; TextView error;
  void show(){dialog.setTitle(tr("Пароли Rusty","Rusty passwords"));ScrollView sc=new ScrollView(MainActivity.this);sc.addView(body);body.setPadding(dp(18),dp(15),dp(18),dp(14));body.setBackgroundColor(BAR);dialog.setContentView(sc);dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);dialog.setOnDismissListener(d->{closed=true;timer.removeCallbacks(lock);clear();vault("lock","");vaultDialog=null;});dialog.show();dialog.getWindow().setLayout(Math.min(dp(510),getResources().getDisplayMetrics().widthPixels-dp(40)),-2);render(vault("status",""));bump();}
  void bump(){timer.removeCallbacks(lock);timer.postDelayed(lock,300_000);}
  void clear(){for(EditText e:fields)e.setText("");fields.clear();body.removeAllViews();}
  EditText input(String label,String current,boolean secret){body.addView(label(label,13,MUTED));EditText e=field(label,secret);e.setText(current);e.setOnFocusChangeListener((w,f)->{if(f)bump();});e.setOnClickListener(v->keyboard(e));fields.add(e);body.addView(e,new LinearLayout.LayoutParams(-1,dp(43)));gap(body,6);return e;}
  void action(String label,Runnable task,boolean primary){body.addView(button(label,label,()->{bump();task.run();},primary),new LinearLayout.LayoutParams(-1,dp(40)));gap(body,5);}
  String message(String c){switch(c){case "weak":return tr("Минимум 12 символов. Используй уникальный длинный пароль.","Use a unique password of at least 12 characters.");case "mismatch":return tr("Пароли не совпадают.","Passwords do not match.");case "wrong":return tr("Неверный пароль или хранилище повреждено.","Wrong password or damaged vault.");case "corrupt":return tr("Файл повреждён; не перезаписывается.","Vault damaged; not overwritten.");case "busy":return tr("Хранилище уже открыто.","Vault already open.");case "invalid":return tr("Укажите название и проверьте длину полей.","Enter a title and check field lengths.");default:return tr("Не удалось открыть или сохранить данные.","Could not open or save data.");}}
  void render(JSONObject data){if(closed)return;if(data.has("error")){if(error!=null)error.setText(message(data.optString("error")));return;}clear();String mode=data.optString("mode");body.addView(label(tr("Пароли Rusty","Rusty passwords"),23,FG));gap(body,10);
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
   CheckBox reveal=new CheckBox(MainActivity.this);reveal.setText(tr("Показать пароль и заметку","Show password and note"));reveal.setOnCheckedChangeListener((b,x)->{for(int i=4;i<6;i++)values[i].setInputType(InputType.TYPE_CLASS_TEXT|(x?InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD:InputType.TYPE_TEXT_VARIATION_PASSWORD));});body.addView(reveal);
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
