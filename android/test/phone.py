"""Run with the host's release pipeline example and an optional screenshot directory."""
from pathlib import Path
import base64, tempfile, subprocess, sys, json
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
    p.locator('#export:enabled').wait_for()
    def settle():
        p.wait_for_timeout(45)
        assert not errors,errors
        p.locator('#slice:enabled').wait_for(state='attached')
    def snap(label):
        settle()
        if label=='simplify':p.locator('#afterCount').filter(has_text='areas').wait_for()
        if images:p.screenshot(path=images/f'{width}-{label}.png',animations='disabled',timeout=12000)
        over=p.evaluate("""()=>[...document.querySelectorAll('body,main,.toolbar,#dock,#modeBar,.stats,main>aside,.panel,#modalBody,#exportBody,#fileNameRow,#phoneInfo,#measureBar,.controls,#phoneTrack,.quickOptions,.layer,#modes,#selectionStrip,#patternTiles,.zoneActions,#setupJump,#fabricTry,.fpPhoto,.fpRight,.fpScroll,#reviewActions,#fabricChoices,.surfaceActions,#canvasColors,#profileChoices,#fillChoices')].filter(e=>e.clientWidth>0&&e.scrollWidth-e.clientWidth>2).map(e=>[e.id||e.className,e.scrollWidth-e.clientWidth])""")
        if over:print('overflow',label,over,flush=True)
        assert not over,(width,height,label,over)
    def tap(s):
        p.locator(s).first.tap()
        settle()
    def tap_sticky(s):
        # Locator.tap scrolls sticky elements to their original position.
        r=p.locator(s).bounding_box()
        p.touchscreen.tap(r['x']+r['width']/2,r['y']+r['height']/2)
        settle()
    def rx(typ,**extra):p.evaluate('m=>receive(m)',dict(type=typ,**extra))
    def drives(linked=False):
        rx('drives',usb=True,items=[dict(id='3303-012A',label='Test drive',bytes=1024**3,linked=linked,writable=True)])
    def fabric_preview():
        tap('#tryFabricPhone')
        p.locator('#fpSave:enabled').wait_for()
        snap('fabric')
        tap('#fpCamera')
        assert sent[-1]==dict(type='fabric',source='camera')
        rx('fabric')
        tap('#fpPick')
        assert sent[-1]==dict(type='fabric',source='photo')
        rx('fabric',url=doc['url'])
        p.locator('#fpSave:enabled').wait_for()
        tap('#fpOriginal')
        assert p.locator('#fpSave').is_disabled()
        tap('#fpOriginal')
        tap('#fpSave')
        for _ in range(40):
            if sent[-1].get('source')=='save':break
            p.wait_for_timeout(100)
        assert sent[-1].get('source')=='save'
        assert base64.b64decode(sent[-1]['png']).startswith(b'\x89PNG\r\n\x1a\n')
        rx('fabric',message='Saved')
        rx('back')
        assert not p.locator('#fabricTry').is_visible()
        assert p.locator('#stitches').inner_text()=='6,069'
        assert not p.locator('#filename.dirty').count()
    try:
        snap('main')
        assert p.locator('#measure').inner_text()=='96.6 × 78.6 mm'
        assert p.locator('#stitches').inner_text()=='6,069'
        if width in (320,390,820,860):
            tap('#canvasPhone');snap('canvas')
            tap('[data-material=denim]')
            p.locator('#canvasHex').fill('#zzz')
            assert p.locator('#applyCanvas').is_disabled()
            p.locator('#canvasHex').fill('#25415F')
            tap('#applyCanvas');snap('denim')
            assert not p.locator('#filename.dirty').count()
            tap('#canvasPhone');tap('#defaultCanvas');tap('#applyCanvas')
            fabric_preview()
            tap('#trySample')
            snap('sample-fills')
            assert '8 areas' in p.locator('#zoneTitle').inner_text()
            assert p.locator('#patternTiles [data-motif-choice]').count()==12
            assert p.locator('#areaColor').get_attribute('data-selection')=='8 areas'
            assert p.locator('#fillJump').inner_text().strip()=='Areas'
            tap_sticky('#fillJump');snap('sample-areas')
            assert p.locator('#fillJump').inner_text().strip()=='Fills'
            assert p.evaluate("""()=>document.getElementById('skipZone').getBoundingClientRect().bottom
                <=document.getElementById('zonePanel').getBoundingClientRect().bottom""")
            tap_sticky('#fillJump')
            if width==390:
                tap_sticky('#areaColor');tap('[data-thread="1"]')
                assert p.locator('#areaColor strong').inner_text()=='Black 002'
                assert p.locator('#fillJump').inner_text().strip()=='Areas'
                snap('fill-recolored')
                tap('#undo')
                if p.locator('#fillJump').inner_text().strip()=='Fills':tap_sticky('#fillJump')
            tap('[data-motif-choice=zigzag]');snap('sample-zigzag')
            assert p.locator('#stitches').inner_text()=='5,708'
            p.locator('#zoneMode').evaluate("e=>e.scrollIntoView({block:'start'})")
            snap('sample-settings')
            assert p.locator('main>aside').evaluate('e=>e.scrollTop')==0
            assert p.evaluate("""()=>['pickAgain','fillJump','areaColor'].every(id=>{
                const e=document.getElementById(id),r=e.getBoundingClientRect();
                return e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
            })""")
            tap('#undo');tap_sticky('#pickAgain')
            assert p.locator('[data-color]').first.is_visible()
            assert p.locator('#zonePanel').evaluate('e=>e.scrollTop')==0
            tap('#doneSheet')
            tap('#compare');snap('compare')
            p.locator('#splitHandle').press('ArrowRight')
            p.locator('#splitHandle[aria-valuenow="51"]').wait_for()
            rx('back');assert not p.locator('#splitHandle').is_visible()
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
        if width in (320,390,820,860):
            tap('#profileGuide');snap('profiles')
            assert p.locator('[data-profile-choice]').count()==7
            rx('back')
            tap('[data-jump=modes]');snap('pattern')
            tap('#browsePatterns');snap('patterns')
            assert p.locator('[data-fill-choice]').count()==12
            rx('back')
            tap('[data-jump=advanced]');snap('advanced')
            assert p.locator('details#advanced[open]').is_visible()
            tap('[data-jump=profiles]')
            if width<620:
                tap('#expandSheet');snap('expanded')
                assert p.locator('body.expanded').count()
                assert not p.locator('dialog[open]').count(), 'tap reached a control beneath the expanding title'
                rx('back');assert not p.locator('body.expanded').count()
        tap('#single');assert p.locator('#stops').inner_text()=='0'
        snapshot=next(m for m in reversed(sent) if m['type']=='dirty')
        assert snapshot['value'] and snapshot['settings']==sent[-1]['settings']
        assert snapshot['document']==1 and snapshot['revision']>1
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
        tap_sticky('#areaColor');snap('colors')
        tap('[data-thread="1"]')
        assert len(sent[-1]['settings']['area_threads'])==8
        assert 'Blue 207' not in p.locator('#areaColor').inner_text()
        assert 'Blue 207' in p.locator('#zoneTitle').inner_text()
        assert p.locator('#fillJump').inner_text().strip()=='Fills'
        snap('recolored')
        tap('#undo');tap('#onlyZone')
        assert len(sent[-1]['settings']['exclude'])==42
        tap('#undo')
        tap('[data-motif-choice=zigzag]');snap('zigzag')
        assert p.locator('#stitches').inner_text()=='5,708'
        tap('#undo');tap('#doneSheet')
        assert p.locator('#stitches').inner_text()=='6,069'
        tap('#export');snap('save')
        assert p.locator('#jefName').input_value()=='BLUEGARD'
        if width==390:
            p.locator('#jefName').fill('FLOWER7')
            same=dict(id='3303-012A',label='Test drive',bytes=1024**3,linked=True,writable=True)
            other=dict(same,id='1245-F000',label='Backup')
            rx('drives',usb=True,items=[other,same])
            tap('[data-drive="1"]')
            tap('#reviewSheet');snap('run-sheet')
            assert p.locator('[data-seek]').count()==6
            tap('[data-seek="0"]')
            assert p.locator('#seek').input_value()=='0'
            tap('#playerTools')
            tap('#export')
            assert p.locator('#jefName').input_value()=='FLOWER7'
            assert p.locator('[data-drive="1"]').get_attribute('aria-pressed')=='true'
            tap('#reviewFabric')
            p.locator('#fpSave:enabled').wait_for()
            rx('drives',usb=True,items=[same,other])
            rx('back');tap('#export')
            assert p.locator('#jefName').input_value()=='FLOWER7'
            assert p.locator('[data-drive="0"]').get_attribute('aria-pressed')=='true'
            tap('#phoneSave');rx('cancel')
            assert p.locator('#jefName').input_value()=='FLOWER7'
            assert p.locator('[data-drive="0"]').get_attribute('aria-pressed')=='true'
            p.locator('#jefName').fill('BLUEGARD')
            rx('drives',usb=True,items=[same,same])
            assert not p.locator('#writeDrive').count()
            assert 'same ID' in p.locator('#usbAdvice').inner_text()
            rx('drives',usb=True,items=[dict(same,writable=False)])
            assert not p.locator('#writeDrive').count()
            assert 'read-only' in p.locator('#usbAdvice').inner_text()
            drives(True);tap('#writeDrive')
            rx('busy',message='Verifying')
            rx('drives',usb=False,items=[])
            rx('error',message='Drive unplugged')
            assert p.locator('#jefName').input_value()=='BLUEGARD'
            assert p.locator('#usbError').inner_text()=='Drive unplugged'
            assert not p.locator('#writeDrive').count()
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
    for w,h in [(390,818),(320,620),(820,352),(640,320),(360,710),(860,390),(768,1000)]:
        exercise(b,folder,w,h)
    b.close()
