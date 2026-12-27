from pathlib import Path
from playwright.sync_api import sync_playwright
import shutil
root=Path('windows/src/ui.html').resolve()
output=Path('screenshots/windows-ui'); output.mkdir(parents=True,exist_ok=True)
chrome=shutil.which('google-chrome') or shutil.which('chromium')
assert chrome, 'Chromium executable not found'
state=dict(tabs=[dict(id=1,title='',url='',loading=False,back=False,forward=False)],active=1,lang='ru',bookmarks=[],panel='',version='0.6.1',transfers=[],proxy='',autoUpdate=True,updateStatus='',updateReady=False)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=chrome,headless=True,args=['--no-sandbox','--disable-gpu','--disable-dev-shm-usage'])
 for w,h in [(1180,760),(850,600),(620,400),(1600,500)]:
  p=b.new_page(viewport={'width':w,'height':h},device_scale_factor=1)
  errors=[];p.on('pageerror',lambda e: errors.append(str(e)))
  p.add_init_script("window.ipc={postMessage:s=>{}}")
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
  p.close()
 b.close()
