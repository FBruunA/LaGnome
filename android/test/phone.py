"""Run with the host's release pipeline example and an optional screenshot directory."""
from pathlib import Path
import tempfile, subprocess, sys, json
from playwright.sync_api import sync_playwright
base=Path(__file__).resolve().parents[1]
pipeline=Path(sys.argv[1]).resolve()
images=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else None
if images:images.mkdir(exist_ok=True,parents=True)

def exercise(browser,folder,width,height):
    p=browser.new_page(viewport=dict(width=width,height=height),has_touch=True,is_mobile=True,locale='en-US')
    p.set_default_timeout(3900)
    errors=[];sent=[]
    p.on('pageerror',lambda e:errors.append(str(e)))
    proc=subprocess.Popen([pipeline,base/'assets/Blue-Garden.loom',folder],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    init=json.loads(proc.stdout.readline());doc=json.loads(proc.stdout.readline())
    doc['demo']=True
    def ipc(msg):
        sent.append(msg)
        if msg['type']=='ready':return [init,doc]
        if msg['type'] not in ['slice','inspect']:return []
        print(json.dumps(msg),file=proc.stdin,flush=True)
        return [json.loads(proc.stdout.readline())]
    p.expose_function('runNative',ipc)
    p.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
    p.goto((folder/'studio.html').as_uri())
    def settle():
        p.wait_for_timeout(210)
        assert not errors,errors
        p.locator('#slice:enabled').wait_for(state='attached')
    def snap(label):
        settle()
        if images:p.screenshot(path=images/f'{width}-{label}.png')
        over=p.evaluate("""()=>[...document.querySelectorAll('body,main,.toolbar,#dock,#modeBar,.stats,main>aside,.panel,#modalBody,#exportBody,#fileNameRow,#phoneInfo,#measureBar,.controls,#phoneTrack,.quickOptions,.layer,#modes,#patternTiles,.zoneActions')].filter(e=>e.clientWidth>0&&e.scrollWidth-e.clientWidth>2).map(e=>[e.id||e.className,e.scrollWidth-e.clientWidth])""")
        if over:print('overflow',label,over,flush=True)
        assert not over,(width,height,label,over)
    def tap(s):
        p.locator(s).first.tap()
        settle()
    def rx(typ,**extra):p.evaluate('m=>receive(m)',dict(type=typ,**extra))
    def drives(linked=False):
        rx('drives',usb=True,items=[dict(id='3303-012A',label='Test drive',bytes=1024**3,linked=linked,writable=True)])
    try:
        snap('main')
        assert p.locator('#measure').inner_text()=='96.6 × 78.6 mm'
        assert p.locator('#stitches').inner_text()=='6,069'
        tap('#gallery');assert sent[-1]['type']=='gallery'
        tap('#files');snap('files')
        tap('#browse');assert sent[-1]['type']=='open'
        tap('#files');tap('#fieldGuide')
        assert p.locator('#manual').is_visible()
        assert not p.locator('#manualSearch').evaluate('e=>e===document.activeElement')
        assert 'Choose USB folder' in p.locator('#ch-transfer').inner_text()
        rx('back')
        assert not p.locator('#manual').is_visible()
        tap('#playerTools');snap('timeline')
        tap('#playerTools')
        tap('#dock [data-panel=setup]');snap('setup')
        tap('#single');assert p.locator('#stops').inner_text()=='0'
        tap('#single');assert p.locator('#stops').inner_text()=='5'
        tap('#dock [data-panel=sequence]');snap('threads')
        tap('[data-view=trace]');snap('zones')
        assert p.locator('#zonePanel').is_visible()
        tap('#simplify');snap('simplify')
        assert 'areas' in p.locator('#afterCount').inner_text()
        tap('#leaveSimple')
        tap('#multiPick')
        tap('[data-color="1"]');tap('[data-color="2"]')
        assert p.locator('#chooseZone').inner_text()=='Edit 13 areas'
        tap('#chooseZone')
        assert '13 areas' in p.locator('#zoneTitle').inner_text()
        tap('#pickAgain');tap('#noShapes');tap('#simplify');snap('simplify')
        assert 'areas' in p.locator('#afterCount').inner_text()
        tap('#leaveSimple')
        tap('#multiPick')
        tap('[data-color="1"]');snap('pick')
        assert '8 areas' in p.locator('#zoneTitle').inner_text()
        tap('#areaColor');snap('colors')
        tap('[data-thread="1"]')
        assert len(sent[-1]['settings']['area_threads'])==8
        tap('#undo');tap('#onlyZone')
        assert len(sent[-1]['settings']['exclude'])==42
        tap('#undo')
        tap('[data-motif-choice=zigzag]');snap('zigzag')
        assert p.locator('#stitches').inner_text()=='5,708'
        tap('#undo');tap('#doneSheet')
        assert p.locator('#stitches').inner_text()=='6,069'
        tap('#export');snap('save')
        assert p.locator('#jefName').input_value()=='BLUEGARD'
        p.locator('#jefName').fill('COM1')
        tap('#phoneSave')
        assert p.locator('#nameError').is_visible()
        p.locator('#jefName').fill('BLUEGARD')
        drives();snap('found')
        tap('#linkDrive');assert sent[-1]['type']=='link'
        drives(True);rx('linked',drive='3303-012A');snap('linked')
        tap('#writeDrive')
        assert sent[-1]['type']=='export' and sent[-1]['drive']=='3303-012A'
        rx('busy',message='Verifying');rx('transferred',name='BLUEGARD.JEF',drive='3303-012A')
        snap('done')
        tap('#allDone');tap('#files');tap('#keepProject')
        assert sent[-1]['type']=='save'
        rx('cancel')
        print(width,height,'passed',flush=True)
    finally:
        if errors:print(errors)
        p.close();proc.terminate();proc.wait()
with tempfile.TemporaryDirectory() as out,sync_playwright() as pw:
    folder=Path(out)
    subprocess.run([sys.executable,str(base/'assemble.py'),str(folder)],check=True)
    b=pw.chromium.launch()
    for w,h in [(390,818),(320,620),(360,710),(860,390),(768,1000)]:
        exercise(b,folder,w,h)
    b.close()
