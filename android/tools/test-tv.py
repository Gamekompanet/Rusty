"""Android TV emulator test using real APK, Activity, WebView and native encrypted vault."""
import os, re, subprocess, time, xml.etree.ElementTree as ET
def adb(*args,check=True):
    return subprocess.run(['adb',*args],check=check,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=45).stdout
def tree():
    adb('shell','uiautomator','dump','/sdcard/rusty-test-ui.xml',check=False)
    return ET.fromstring(adb('shell','cat','/sdcard/rusty-test-ui.xml'))
def find(name,kind=None,secs=30):
    end=time.monotonic()+secs; last=''
    while time.monotonic()<end:
        try:
            t=tree();last=ET.tostring(t,encoding='unicode')
            for n in t.iter('node'):
                if (n.get('text')==name or n.get('content-desc')==name) and (not kind or kind in n.get('class','')):
                    if n.get('enabled')!='false' and re.findall(r'\d+',n.get('bounds',''))!=['0','0','0','0']:
                        return n
        except Exception:pass
        time.sleep(.5)
    raise AssertionError('Visible control missing: '+name+' UI: '+last[-4000:])
def click(name,kind=None):
    try:n=find(name,kind,secs=7)
    except AssertionError:
        # Scroll inside the actual dialog viewport, not across the soft keyboard.
        for _ in range(4):
            scrolls=[x for x in tree().iter('node') if x.get('scrollable')=='true' and 'ScrollView' in x.get('class','')]
            if not scrolls:raise
            a,b,c,d=map(int,re.findall(r'\d+',scrolls[-1].get('bounds')))
            adb('shell','input','swipe',str((a+c)//2),str(b+(d-b)*4//5),str((a+c)//2),str(b+(d-b)//5),'400')
            try:
                n=find(name,kind,secs=5)
                break
            except AssertionError:pass
        else:raise AssertionError('Could not scroll to '+name)
    a,b,c,d=map(int,re.findall(r'\d+',n.get('bounds')))
    adb('shell','input','tap',str((a+c)//2),str((b+d)//2))
    time.sleep(.3)
def fill(name,value):
    click(name,'EditText');adb('shell','input','text',value.replace(' ','%s'))
def key(n): adb('shell','input','keyevent',str(n))
def close_keyboard():
    status=adb("shell","dumpsys","input_method")
    if re.search(r"(?:mInputShown|mIsInputViewShown)=true",status):key(4);time.sleep(.4)
def screen(name):
    with open(name,'wb') as f:subprocess.run(['adb','exec-out','screencap','-p'],stdout=f,check=True,timeout=15)
apk=os.environ['RUSTY_ANDROID_APK']
if os.getenv('RUSTY_STABLE','true')=='true': print(adb('install','-r','dist/rusty-0.6.6-android.apk'))
print(adb('install','-r',apk))
print(adb('shell','am','start','-a','android.intent.action.MAIN','-c','android.intent.category.LEANBACK_LAUNCHER','-n','com.gamekompanet.rusty/.MainActivity'))
find('Пароли','Button',60);find('Настройки','Button');screen('tv-home.png')
click('Настройки','Button');find('Тема и обои   ›','Button');screen('tv-settings.png')
click('Тема и обои   ›','Button');find('Применить цвет','Button');screen('tv-theme.png')
key(4);time.sleep(.6);key(4);time.sleep(.6)
click('Новая вкладка','Button');find('Вкладка 2','Button')
click('Закрыть вкладку','Button');find('Вкладка 1','Button')
# D-pad/menu key leads to the native search/address field; remote typing reaches a real local WebView page.
key(82)
n=find('Поиск или адрес сайта','EditText')
assert n.get('focused')=='true', 'remote MENU should focus address'
adb('shell','input','text','http://127.0.0.1:18767/index.html')
key(66)
find('Rusty TV smoke OK',secs=45);screen('tv-page.png')
click('Добавить закладку','Button');click('Сохранить','Button')
find('Изменить закладку','Button')
click('Главная','Button');find('Пароли','Button')
click('Rusty TV smoke OK','Button')
click('Изменить закладку','Button');click('Удалить','Button')
find('Добавить закладку','Button')
click('Главная','Button')
click('Пароли','Button')
fill('Мастер-пароль','test-only-master-482')
fill('Повторите пароль','test-only-master-482')
close_keyboard()
click('Создать','Button')
find('+ Добавить запись','Button',60);click('+ Добавить запись','Button')
fill('Название','TestRecord');key(4);time.sleep(.6) # native TV IME is open after tapping the title field
fill('Пароль','fixture-secret-42');close_keyboard()
click('Сохранить','Button');find('TestRecord','Button')
click('Заблокировать','Button')
find('Мастер-пароль','EditText')
fill('Мастер-пароль','test-only-master-482');close_keyboard();click('Открыть','Button')
find('TestRecord','Button',60);click('TestRecord','Button')
find('Пароль','EditText');click('Показать пароль и заметку','CheckBox')
find('fixture-secret-42','EditText');click('Заблокировать','Button')
click('Закрыть','Button')
print('Android TV: launch, remote focus, WebView local navigation, master-password creation, encrypted save, lock and unlock verified.')
