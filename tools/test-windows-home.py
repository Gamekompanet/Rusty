from pathlib import Path
from playwright.sync_api import sync_playwright
import shutil
root=Path('windows/src/ui.html').resolve()
output=Path('screenshots/windows-ui'); output.mkdir(parents=True,exist_ok=True)
chrome=shutil.which('google-chrome') or shutil.which('chromium')
assert chrome, 'Chromium executable not found'
state=dict(tabs=[dict(id=1,title='',url='',loading=False,back=False,forward=False)],active=1,lang='ru',bookmarks=[],panel='',version='0.6.1',transfers=[],proxy='',autoUpdate=True,updateStatus='',updateReady=False,accent='#ff935e',wallpaper=False)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=chrome,headless=True,args=['--no-sandbox','--disable-gpu','--disable-dev-shm-usage'])
 for w,h in [(1180,760),(850,600),(620,400),(1600,500)]:
  p=b.new_page(viewport={'width':w,'height':h},device_scale_factor=1)
  errors=[];p.on('pageerror',lambda e: errors.append(str(e)))
  p.add_init_script("window.ipc={calls:[],postMessage:s=>window.ipc.calls.push(JSON.parse(s))}")
  p.goto(root.as_uri());p.evaluate('s=>window.setState(s)',state);p.wait_for_timeout(200)
  boxes=p.evaluate("""()=>Object.fromEntries(['bar','tabs','home','searchform','quick','bookmarks','bookmarkSummary','sunDisc','body'].map(x=>{let r=document.getElementById(x).getBoundingClientRect();return[x,[r.left,r.top,r.right,r.bottom]]}))""")
  print(w,h,boxes,'errors',errors)
  assert not errors
  assert boxes['searchform'][0]>=0 and boxes['searchform'][2]<=w
  assert boxes['home'][1]>=92 and boxes['home'][3]<=h
  assert boxes['bookmarkSummary'][3]<=h+1
  sun=boxes['sunDisc'];body=boxes['body']
  assert abs((sun[2]-sun[0])-(sun[3]-sun[1]))<1, 'sun must stay circular'
  assert sun[0]>=body[0] and sun[2]<=body[2] and sun[1]>=body[1] and sun[3]<=body[3], 'sun clipped by viewport'
  assert (body[3]-sun[3]) >= (body[3]-body[1])*.15, 'sun too low behind mountains'

  p.screenshot(path=str(output/f'windows-home-{w}.png'))
  p.locator('#bookmarkSummary').click()
  assert p.locator('#bookmarkDetails').evaluate('(e)=>e.open')
  p.evaluate('s=>window.setState(s)',state)
  assert p.locator('#bookmarkDetails').evaluate('(e)=>e.open')
  if w==1180:
   p.evaluate('s=>window.setState({...s,panel:"settings"})',state)
   assert p.get_by_text('Тема оформления',exact=True).is_visible()
   p.evaluate('s=>window.setState({...s,panel:"theme"})',state)
   p.locator('#themeHex').fill('#42a5f5')
   p.get_by_role('button',name='Применить').click()
   assert p.evaluate("window.ipc.calls.some(c=>c.cmd==='theme_color'&&c.value==='#42a5f5')")
   import struct,zlib
   fixture=output/'fixture.png'
   def chunk(n,d):return struct.pack('>I',len(d))+n+d+struct.pack('>I',zlib.crc32(n+d)&0xffffffff)
   fixture.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',80,48,8,2,0,0,0))+chunk(b'IDAT',zlib.compress((b'\x00'+bytes([20,97,135])*80)*48))+chunk(b'IEND',b''))
   p.locator('#themeWallpaper').set_input_files(str(fixture))
   # DevTools evaluate respects the local UI's strict CSP, unlike wait_for_function's internal string eval.
   for _ in range(50):
    if p.evaluate("window.ipc.calls.some(c=>c.cmd==='theme_wallpaper')"):break
    p.wait_for_timeout(100)
   assert p.evaluate("window.ipc.calls.some(c=>c.cmd==='theme_wallpaper')"),p.locator('#themeStatus').inner_text()
   wallpaper=p.evaluate("window.ipc.calls.find(c=>c.cmd==='theme_wallpaper').value")
   assert wallpaper.startswith('data:image/jpeg;base64,/9j/')
   p.evaluate('t=>window.applyTheme(t)',dict(accent='#42a5f5',wallpaper=wallpaper))
   assert p.evaluate("getComputedStyle(document.getElementById('plus')).backgroundColor")== 'rgb(66, 165, 245)'
   assert p.locator('#body').evaluate("(e)=>e.classList.contains('custom-wallpaper')")
   assert not p.locator('.sun-disc').is_visible()
   p.screenshot(path=str(output/'theme-settings.png'))
   p.evaluate('s=>window.setState(s)',state)
   p.screenshot(path=str(output/'custom-wallpaper.png'))
   p.evaluate('s=>window.setState({...s,panel:"theme"})',state)
   p.get_by_role('button',name='Восстановить оформление').click()
   assert p.evaluate("window.ipc.calls.some(c=>c.cmd==='theme_reset')")
   p.evaluate('window.applyTheme({accent:"#ff935e",wallpaper:null})')
   assert not p.locator('#body').evaluate("(e)=>e.classList.contains('custom-wallpaper')")
   print('Windows appearance UI: accent, local file selection, wallpaper and reset verified.')
  p.close()
 b.close()
