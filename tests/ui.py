"""End-to-end interface tests against the Rust pipeline example.

Run from the project directory after building the release example:
    cargo build --release --example pipeline
    python -m pip install playwright
    python -m playwright install chromium webkit
    python tests/ui.py chromium
    python tests/ui.py webkit
Use --pipeline PATH to test a binary from a custom Cargo target directory.
Native file dialogs are replaced by a temporary directory, and the IPC
transport is emulated. No browser extension or embroidery machine is used.
"""
from pathlib import Path
import argparse
import base64
import json
import os
import subprocess as sp
import tempfile

from playwright.sync_api import sync_playwright


root=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("browser",nargs="?",choices=("chromium","webkit"),default="chromium")
parser.add_argument("--pipeline",type=Path,default=root/"target"/"release"/"examples"/("pipeline.exe" if os.name=="nt" else "pipeline"))
parser.add_argument("--startup-only",action="store_true",help="Only check the startup and modal guards")
parser.add_argument("--screenshots",type=Path,help="Optional directory for layout screenshots")
args=parser.parse_args()
if args.screenshots:
    args.screenshots.mkdir(parents=True,exist_ok=True)
pipeline=args.pipeline.resolve()
ui=root/"ui"
html=(ui/"index.html").read_text(encoding="utf-8")
html=html.replace('<link rel="stylesheet" href="style.css">','<style>'+(ui/"style.css").read_text(encoding="utf-8")+'</style>')
html=html.replace('<script src="app.js"></script>','<script>'+(ui/"app.js").read_text(encoding="utf-8")+'</script>')
logo=next((p for p in (ui/"gnome.png",root/"assets"/"gnome.png",root/"assets"/"LaGnome.png") if p.exists()),None)
if logo:
    html=html.replace('src="gnome.png"','src="data:image/png;base64,'+base64.b64encode(logo.read_bytes()).decode('ascii')+'"')
tmp=tempfile.TemporaryDirectory()
dest=Path(tmp.name)
engine=sp.Popen([pipeline,'-',dest],stdin=sp.PIPE,stdout=sp.PIPE,text=True,encoding="utf-8")
read=lambda:json.loads(engine.stdout.readline())
init=read()
doc=read()
events=[]
errors=[]
responses=[]
def run(msg):
    kind=msg['type']
    events.append(msg)
    if kind=='ready':return [init]
    if kind in {'slice','export','svg','save'}:
        engine.stdin.write(json.dumps(msg)+'\n')
        engine.stdin.flush()
        result=read()
        if kind=='slice': responses[:]=[result]
        return [result]
    return []
def last(kind):
    return next(event for event in reversed(events) if event['type']==kind)
def wait():
    page.wait_for_function('!document.querySelector("#slice").disabled')
    assert responses, 'No preview received'
    assert responses[-1]['type']=='plan',responses[-1].get('message')
    assert not errors,errors
    return last('slice')['settings']
def click(el, delay=False):
    page.locator(el).first.click()
    if not delay:return wait()
def step(name):
    print(name,flush=True)
def fill(el,value):
    field=page.locator(el)
    field.fill(str(value))
    field.press('Enter')
    return wait()
def move(p,dx,dy):
    x,y=p
    page.mouse.move(x,y)
    page.mouse.down()
    page.mouse.move(x+dx,y+dy,steps=6)
    page.mouse.up()
    return wait()
def smooth(value, selector='#smoothing'):
    page.locator(selector).evaluate('''(slider, value) => {
        slider.value=value;
        slider.dispatchEvent(new Event('input',{bubbles:true}));
        slider.dispatchEvent(new Event('change',{bubbles:true}));
    }''',value)
    assert page.locator(selector+'Value').inner_text()==str(value)+'%'
    return wait()
def seek(n):
    page.locator('#seek').evaluate('(el,n)=>{el.value=n;el.dispatchEvent(new Event("input",{bubbles:true}))}',n)
try:
    with sync_playwright() as pw:
        browser=getattr(pw,args.browser).launch(headless=True)
        page=browser.new_page(viewport={'width':980,'height':680},device_scale_factor=1)
        page.set_default_timeout(10000)
        page.on('pageerror',lambda e: errors.append(str(e)))
        page.expose_function('runNative',run)
        page.evaluate('() => {window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}}')
        page.set_content(html)
        assert page.locator('#save').is_disabled()
        assert page.locator('#export').is_disabled()
        assert page.locator('#slice').is_disabled()
        for key in ('Control+s','Control+e','Control+Enter','ArrowLeft','p','r','Space'):
            page.keyboard.press(key)
        page.locator('#help').click()
        assert page.locator('#dialog').is_visible()
        for key in ('Control+s','Control+o','Control+e','Control+Enter','r','m'):
            page.keyboard.press(key)
        page.keyboard.press('Escape')
        assert not page.locator('#dialog').is_visible()
        assert not errors,errors
        assert [event['type'] for event in events]==['ready'],events
        step('Startup before a document arrives, disabled actions and open modal')
        page.evaluate('d=>window.receive(d)',doc)
        page.wait_for_function("document.querySelector('#export').disabled === false")
        wait()
        assert page.locator('#threads').inner_text()=='5'
        assert page.locator('#stops').inner_text()=='4'
        assert len(responses[-1]['shapes'])
        step('Startup and automatic stops')
        for w,h in ((980,680),(1360,845),(1100,768),(1800,1020)):
            page.set_viewport_size(dict(width=w,height=h))
            page.wait_for_timeout(50)
            if args.screenshots:
                page.screenshot(path=args.screenshots/f"{args.browser}-{w}x{h}.png")
            assert page.evaluate('''() => {
                const fits=sel=>{const el=document.querySelector(sel);
                return el.clientWidth>=el.scrollWidth-1;};
                return ['body','.toolbar','.stats','.controls','#setup','.tabs'].every(fits);
            }'''),(w,h)
        page.set_viewport_size(dict(width=980,height=680))
        page.evaluate('() => { window.showMachineGuide=() => window.guideOpened=true; }')
        click('#guide')
        assert page.evaluate('window.guideOpened')
        page.evaluate('() => { window.guideOpened=false; }')
        page.keyboard.press('F1')
        assert page.evaluate('window.guideOpened')
        click('#help')
        assert page.locator('#dialog').is_visible()
        before=len(events)
        for key in ('r','m','Control+s','Control+o','Control+e','Control+Enter'):
            page.keyboard.press(key)
        page.wait_for_timeout(260)
        assert len(events)==before
        assert not errors,errors
        page.keyboard.press('Escape')
        assert not page.locator('#dialog').is_visible()
        step('Modal guard with active document')
        if args.startup_only:
            browser.close()
            raise SystemExit(0)
        click('#help')
        click('#patternDemo')
        assert last('sampler')
        click('#help')
        click('#gnomeDemo')
        assert last('mascot')
        click('#help')
        click('#demo')
        assert last('demo')
        page.keyboard.press('Control+o')
        page.wait_for_timeout(100)
        assert last('open')
        page.evaluate('receive({type:"busy",message:"Opening"})')
        assert page.locator('#overlay').is_visible()
        page.evaluate('receive({type:"cancel"})')
        assert not page.locator('#overlay').is_visible()
        page.evaluate('receive({type:"error",message:"Unable to open"})')
        assert 'Unable to open' in page.locator('#dialog').inner_text()
        click('#close')
        step('Desktop sizes, modal, samples and file chooser events')
        assert not page.locator('#advanced').evaluate('el=>el.open')
        for name in ('woven','light','knit','towel','logo','outline','auto'):
            page.locator('#profile').select_option(name)
            s=wait()
            assert page.locator('#profile').input_value()==name
            assert not s['order'] and s['colors']==doc['settings']['colors']
        assert s['mode']=='both' and s['length']==3 and s['spacing']==0.45
        assert click('#undo')['mode']=='outline'
        assert click('#redo')['mode']=='both'
        step('All presets and profile history')
        page.locator('#profile').select_option('logo')
        assert wait()['spacing']==0.4
        page.locator('#pattern').select_option('wave')
        combined=wait()
        assert combined['spacing']==0.4 and combined['underlay'] and combined['pattern']=='wave'
        assert page.locator('#profile').input_value()=='logo'
        assert 'Wave' in page.locator('#profileHint').inner_text() and '0.40 mm' in page.locator('#profileHint').inner_text()
        assert click('#undo')['pattern']=='tatami'
        assert click('#undo')['spacing']==0.45
        page.locator('#pattern').select_option('wave')
        assert wait()['pattern']=='wave'
        page.locator('#profile').select_option('logo')
        assert wait()==combined
        page.locator('#profile').select_option('outline')
        assert wait()['pattern']=='wave' and page.locator('#pattern').is_disabled()
        page.locator('#profile').select_option('light')
        assert wait()['pattern']=='wave' and wait()['spacing']==0.6
        assert page.locator('#profile').input_value()=='light'
        click('#reset')
        step('Profile and pattern selection in either order, history and hidden fills')
        assert click('[data-hoop=C]')['width']==46
        assert click('[data-hoop=B]')['hoop']=='B'
        assert click('#maximize')['width']==136
        assert click('#rotate')['rotation']==90
        assert click('#mirror')['mirror']
        assert click('#undo')['mirror']==False
        assert click('#redo')['mirror']
        assert fill('#width','60')['width']>80
        assert fill('#x','8')['x']==8
        assert click('#center')['x']==0
        assert last('dirty')['value']
        step('Hoops, positioning, undo and redo')
        page.evaluate('d=>window.receive(d)',doc)
        wait()
        click('[data-view=artwork]')
        canvas=page.locator('#canvas').bounding_box()
        cx=(canvas['width']+22)/2
        cy=canvas['y']+(canvas['height']+26)/2
        s=move((cx,cy),25,20)
        assert s['x']>1 and s['y']>1, s
        click('#center')
        mm=min((canvas['width']-138)/126,(canvas['height']-169)/110)
        s=move((cx+45*mm,cy+45*doc['height']/doc['width']*mm),-12,-9)
        assert s['width']<90, s
        step('Direct manipulation, drag and resize')
        click('[data-view=trace]');click('#skipAreas')
        shapes=responses[-1]['shapes']
        pnt=page.locator('#canvas').evaluate("""(el,shapes)=>{const box=el.getBoundingClientRect();
            const ctx=el.getContext('2d');const path=new Path2D();
            for(const ring of shapes[0].paths){path.moveTo(...ring[0]);ring.slice(1).forEach(p=>path.lineTo(...p));path.closePath()}
            const mm=Math.min((box.width-138)/126,(box.height-169)/110);
            for(let y=-35;y<=35;y+=0.1)for(let x=-45;x<=45;x+=0.1)if(ctx.isPointInPath(path,x,y,'evenodd')&&ctx.isPointInPath(path,x+0.6,y+0.6,'evenodd'))return [(box.width+22)/2+(x+.3)*mm,box.y+(box.height+26)/2+(y+.3)*mm];
        }""", shapes)
        assert pnt,pnt
        page.mouse.click(*pnt)
        assert len(wait()['exclude'])==1,last('slice')
        original=wait()
        click('[data-panel=setup]')
        assert original['smoothing']==65
        unsmoothed=smooth(0)
        assert unsmoothed['smoothing']==0
        assert unsmoothed['exclude']==original['exclude']
        assert click('#undo')['smoothing']==65
        click('[data-view=trace]')
        assert not click('#includeAll')['exclude']
        click('#svg')
        page.wait_for_timeout(200)
        assert (dest/'design.svg').exists()
        step('Vector trace skip/restore and SVG output')
        click('[data-panel=setup]')
        assert 'pattern' in init['defaults'], 'Rebuild the release pipeline with pattern support.'
        patterns=['tatami','wave','crosshatch','zigzag','scallop','honeycomb','diamond','ripple','grain','herringbone','lattice','steps']
        assert page.locator('#pattern option').evaluate_all('options=>options.map(o=>o.value)')==patterns
        for pattern in patterns[1:]+patterns[:1]:
            page.locator('#pattern').select_option(pattern)
            assert wait()['pattern']==pattern
            assert page.locator('#patternHint svg').is_visible()
            assert page.locator('#patternHint').get_attribute('data-motif').startswith(pattern+'-')
            assert page.locator('#spacingLabel').text_content()==('Ring spacing' if pattern=='ripple' else 'Base spacing')
        step('All twelve global fills and motif keys')
        assert click('[data-mode=bean]')['mode']=='bean'
        assert page.locator('#pattern').is_disabled()
        assert not page.locator('#patternHint').is_visible()
        click('[data-mode=both]')
        click('[data-view=trace]');click('#editZone')
        page.mouse.click(*pnt)
        assert page.locator('#zoneSelection').is_visible()
        assert page.locator('#zonePattern').input_value()=='tatami'
        original=page.locator('#stitches').inner_text()
        for pattern in patterns[2:]+patterns[:2]:
            page.locator('#zonePattern').select_option(pattern)
            s=wait()
            assert len(s['zones'])==1 and s['zones'][0]['pattern']==pattern
            assert s['pattern']=='tatami'
            assert page.locator('#zonePatternHint svg').is_visible()
            assert page.locator('#zonePatternHint').get_attribute('data-motif').startswith(pattern+'-')
            assert page.locator('#zoneAngleLabel').text_content()==('Seam angle' if pattern=='ripple' else 'Fill angle')
        step('All twelve local fills keep the default pattern unchanged')
        assert fill('#zoneAngle','37')['zones'][0]['angle']==37
        assert fill('#zoneSpacing','0.52')['zones'][0]['spacing']==0.52
        assert fill('#zoneLength','2.3')['zones'][0]['length']==2.3
        assert click('#zoneUnderlay')['zones'][0]['underlay']
        zoneSettings=wait()
        changed=smooth(100,'#globalSmoothing')
        assert changed['smoothing']==100 and changed['zones']==zoneSettings['zones']
        assert page.locator('#zoneSelection').is_visible()
        assert click('#undo')['smoothing']==65
        if args.screenshots:
            page.screenshot(path=args.screenshots/f"{args.browser}-zone.png")
        click('#previewZone')
        assert page.locator('#stitches').inner_text()!=original
        assert page.locator('[data-view=stitches]').get_attribute('aria-pressed')=='true'
        if page.locator('#applyLayer').is_enabled():
            s=click('#applyLayer')
            assert len(s['zones'])>1 and len({z['source'] for z in s['zones']})==1
            assert len(click('#undo')['zones'])==1
        page.locator('#zoneMode').select_option('bean')
        assert wait()['zones'][0]['mode']=='bean'
        assert not page.locator('#zonePattern').is_visible()
        assert not click('#zoneReset')['zones']
        assert page.locator('#zonePattern').input_value()=='tatami'
        assert click('#undo')['zones'][0]['mode']=='bean'
        click('#doneZones')
        localBefore=wait()['zones']
        assert page.locator('#profileZones').is_visible()
        page.locator('#profile').select_option('logo')
        assert wait()['zones']==localBefore
        page.locator('#pattern').select_option('ripple')
        assert wait()['zones']==localBefore and page.locator('#profile').input_value()=='logo'
        assert click('#undo')['pattern']=='tatami'
        assert click('#undo')['zones']==localBefore
        step('Local settings survive profile and pattern switches with unchanged cleanup')
        click('#rotate')
        assert page.locator('#retrace').is_visible()
        assert not click('#retrace')['zones']
        assert click('#undo')['zones'][0]['mode']=='bean'
        click('#zones')
        assert not click('#clearZones')['zones']
        click('#skipAreas')
        page.mouse.click(*pnt)
        assert len(wait()['exclude'])==1
        click('#editZone')
        page.mouse.click(*pnt)
        assert not click('#restoreZone')['exclude']
        click('#doneZones')
        step('Global patterns, live zone edits, inherited defaults, reset, undo and skipped areas')
        s=click('#single')
        assert len(set(r['thread'] for r in s['order']))==1
        assert page.locator('#stops').inner_text()=='0'
        click('#singleChoice')
        page.locator('#search').fill('Black')
        s=click('[data-thread="1"]')
        assert all(r['thread']==1 for r in s['order'])
        seek(100)
        assert click('#mark')['marks']==[100]
        changed=smooth(40)
        assert changed['order']==s['order'] and not changed['marks']
        assert click('#undo')['marks']==[100]
        assert not click('#undo')['marks']
        step('Trace smoothing, preserved area choices and pin invalidation')
        click('[data-panel=sequence]')
        click('[data-index="1"] [data-act="expand"]')
        s=click('[data-act="pause"]')
        assert s['order'][1]['pause']
        s=click('[data-act="more"]')
        assert s['order'][1]['stops']==1
        assert page.locator('#stops').inner_text()=='2'
        step('Single spool, chart search and custom stops')
        click('#status')
        assert page.locator('.planRow').count()==3
        click('[data-seek="0"]')
        assert page.locator('#position').inner_text()=='0'
        click('#next')
        assert page.locator('#mark').is_disabled()
        for i in range(4):
            click(f'[data-index="{i}"] [data-act="toggle"]')
        s=click('[data-index="4"] [data-act="toggle"]')
        assert sum(r['enabled'] for r in s['order'])==1
        assert 'one layer' in page.locator('#toast').inner_text()
        step('Block list, boundary restrictions and all-disabled guard')
        s=click('#auto')
        assert s['order']==[]
        s=click('[data-index="0"] [data-act="down"]')
        assert s['order'][0]['source']==1
        s=click('[data-index="0"] [data-act="toggle"]')
        assert not s['order'][0]['enabled']
        assert page.locator('#stops').inner_text()=='3'
        s=click('#auto')
        handle=page.locator('.handle').first.bounding_box()
        target=page.locator('.threadRow').nth(2).bounding_box()
        s=move((handle['x']+3,handle['y']+7),1,target['y']+target['height']-handle['y']-15)
        assert s['order'][2]['source']==0,s
        click('#auto')
        step('Reorder by buttons, visibility and drag')
        click('#previous')
        seek(100)
        s=click('#mark')
        assert s['marks']==[100]
        assert page.locator('#position').inner_text()=='100'
        assert page.locator('#stops').inner_text()=='5'
        s=click('#mark')
        assert not s['marks']
        click('#play')
        page.wait_for_timeout(500)
        click('#play')
        n=int(page.locator('#position').inner_text().replace(',',''))
        assert n>100
        click('#next')
        click('#jumps')
        click('#zoomIn')
        click('#zoomOut')
        click('#home')
        step('Pin, unpin, step, play, zoom and jumps')
        page.keyboard.press('1')
        assert page.locator('[data-view=artwork]').get_attribute('aria-pressed')=='true'
        page.keyboard.press('3')
        assert page.locator('#traceTools').is_visible()
        page.keyboard.press('2')
        page.keyboard.press('g')
        assert page.locator('#grid').get_attribute('aria-pressed')=='false'
        page.keyboard.press('j')
        assert page.locator('#jumps').get_attribute('aria-pressed')=='false'
        seek(125)
        page.keyboard.press('ArrowRight')
        assert page.locator('#position').inner_text()=='126'
        page.keyboard.press('p')
        assert wait()['marks']==[126]
        page.keyboard.press('r')
        assert not wait()['marks']
        page.keyboard.press('Control+z')
        assert wait()['marks']==[126]
        page.keyboard.press('Control+Shift+z')
        assert not wait()['marks']
        page.keyboard.press('Control+z')
        assert wait()['marks']==[126]
        click('[data-panel=sequence]')
        click('#clearPins')
        assert not wait()['marks']
        step('Keyboard shortcuts and pause invalidation')
        click('[data-panel=setup]')
        assert click('[data-mode=outline]')['mode']=='outline'
        assert click('[data-mode=fill]')['mode']=='fill'
        click('#advanced summary')
        assert page.locator('#profile').input_value()=='custom'
        assert fill('#angle','30')['angle']==30
        assert click('#underlay')['underlay']
        assert click('[data-adjust="-1"]')['colors']==4
        click('#reset')
        click('#slice')
        page.keyboard.press('Control+s')
        page.wait_for_timeout(240)
        assert (dest/'design.loom').exists()
        assert not last('dirty')['value']
        page.keyboard.press('Control+e')
        page.wait_for_timeout(240)
        assert (dest/'design.JEF').exists()
        step('Modes, new color count, save project, JEF export')
        s=fill('#spacing','0.01')
        assert s['spacing']==0.3
        s=fill('#length','25')
        assert s['length']==5
        page.locator('#length').fill('4')
        page.keyboard.press('Escape')
        assert float(page.locator('#length').input_value())==5
        assert fill('#colors','1')['colors']==1
        assert page.locator('#single').is_checked()
        assert page.locator('#stops').inner_text()=='0'
        click('#reset')
        assert click('#background')['background']
        click('#reset')
        step('Input limits, escape, palette and background resets')
        sent=last('slice')['id']
        page.evaluate('id=>receive({type:"error",id,message:"Obsolete"})',sent-1)
        assert not page.locator('#issue').is_visible()
        page.evaluate('id=>receive({type:"error",id,message:"No path"})',sent)
        assert page.locator('#issue').is_visible()
        assert page.locator('#export').is_disabled()
        click('#issue')
        assert 'No path' in page.locator('#dialog').inner_text()
        click('#close')
        click('#slice')
        assert not page.locator('#export').is_disabled()
        assert not page.locator('#issue').is_visible()
        step('Stale replies, errors and recovery')
        assert not errors,errors
        print(sum(event['type']=='slice' for event in events),'slices',flush=True)
        browser.close()
finally:
    engine.terminate()
    engine.wait(timeout=5)
    tmp.cleanup()
