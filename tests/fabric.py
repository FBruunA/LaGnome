"""Photo workspace checks using the real compiled stitch plans. No camera access."""
import base64, json, subprocess, sys, tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
pipeline, pages = [Path(p).resolve() for p in sys.argv[1:3]]
shots = Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if shots: shots.mkdir(parents=True,exist_ok=True)

def exercise(browser,folder,mode):
    phone=mode=='android'
    p=browser.new_page(viewport=dict(width=390,height=844) if phone else dict(width=1340,height=860),
        has_touch=phone,is_mobile=phone,locale='en-US')
    p.set_default_timeout(10000)
    errors=[];sent=[];saved=[]
    p.on('pageerror',lambda e: errors.append(str(e)))
    engine=subprocess.Popen([pipeline,'-',folder],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    init,doc=[json.loads(engine.stdout.readline()) for _ in range(2)]
    def ipc(msg):
        kind=msg['type']
        if kind=='ready':return [init,doc]
        if kind=='fabric':
            op=msg['source'];sent.append(op)
            if op=='save':
                raw=base64.b64decode(msg['png'],validate=True)
                assert raw.startswith(b'\x89PNG\r\n\x1a\n')
                saved.append(raw)
                return [dict(type='fabric',message='Saved PNG')]
            if op=='photo':
                if sent.count(op)==1:return [dict(type='fabric')]
                if sent.count(op)==2:return [dict(type='fabric',error="Photo unreadable")]
                url='data:image/png;base64,'+base64.b64encode((root/'ui/gnome.png').read_bytes()).decode()
                return [dict(type='fabric',url=url)]
            if op=='camera':return [dict(type='fabric')]
            return []
        sent.append(kind)
        if kind!='slice':return []
        print(json.dumps(msg),file=engine.stdin,flush=True)
        return [json.loads(engine.stdout.readline())]
    def click(selector):
        item=p.locator(selector).first
        if phone:item.tap()
        else:item.click()
        assert not errors,errors
    def capture(name):
        p.wait_for_timeout(160)
        if shots:p.screenshot(path=shots/(mode+'-'+name+'.png'))
        over=p.evaluate("""()=>[...document.querySelectorAll('#fabricTry,#fabricTry .fpHead,.fpRight,.fpScroll,.fpLine,.fpLegend,.fpPhoto,.fpScaleRow,.fpReference')].filter(el=>el.clientWidth && el.scrollWidth-el.clientWidth>2).map(el=>[el.className||el.id,el.scrollWidth-el.clientWidth])""")
        assert not over,over
        assert p.locator('#fpCanvas').bounding_box()['height']>90
    def ready():
        p.locator('#fabricTry[aria-busy=false]').wait_for()
        p.wait_for_timeout(120)
        assert not errors,errors
    def signature():
        return p.locator('#fpCanvas').evaluate("""c=>{const a=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
            let x=0; for(let i=0;i<a.length;i+=40)x=(x*31+a[i])|0;return x}""")
    try:
        p.expose_function('runNative',ipc)
        p.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
        p.goto((folder/('studio.html' if phone else 'embedded.html')).as_uri())
        p.locator('#slice:enabled').wait_for(state='attached')
        assert not p.locator('#fabricTry').is_visible()
        assert not any(k in ('photo','camera') for k in sent)
        click('#tryFabricPhone' if phone else '#tryFabric')
        ready();capture('first')
        original=signature()
        click('#fpOriginal');ready();blank=signature()
        assert blank!=original and p.locator('#fpSave').is_disabled()
        click('#fpOriginal');ready()
        assert signature()==original
        for selector,value in [('#fpAngle',-26),('#fpTilt',24),('#fpLight',15)]:
            p.locator(selector).evaluate("(e,v)=>{e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}))}",value)
        p.locator('#fpThread').select_option('gloss')
        ready();capture('turned')
        assert signature() not in (original,blank)
        click('#fpSave')
        p.wait_for_function('()=>document.querySelector("#fpStatus").textContent==="Saved PNG"')
        assert len(saved)==1
        if shots:(shots/(mode+'-mockup.png')).write_bytes(saved[-1])
        click('#fpReset');ready()
        click('#fpMeasure')
        assert p.locator('#fpSave').is_disabled()
        box=p.locator('#fpCanvas').bounding_box()
        for fraction in (.32,.57):
            p.mouse.click(box['x']+box['width']*fraction,box['y']+box['height']*.68)
        p.fill('#fpKnown','0')
        assert p.locator('#fpApply').is_disabled()
        p.fill('#fpKnown','100,0')
        click('#fpApply');ready()
        assert 'Matched' in p.inner_text('#fpSizeValue')
        after=signature()
        p.locator('#fpCanvas').press('Shift+ArrowLeft');ready()
        assert after!=signature()
        assert p.inner_text('#fpScaleLabel')=='Reference set'
        p.locator('#fpCanvas').press('+');ready()
        assert p.inner_text('#fpScaleLabel')=='Visual estimate'
        if not phone:
            click('#fpMeasure')
            p.keyboard.press('Escape')
            assert p.is_visible('#fabricTry') and not p.is_visible('#fpCalibration')
            click('#fpMeasure')
            p.keyboard.press('Enter')
            for _ in range(7):p.keyboard.press('Shift+ArrowLeft')
            p.keyboard.press('Enter')
            assert p.locator('#fpKnown').evaluate('el=>el===document.activeElement')
            capture('reference')
            p.fill('#fpKnown','50')
            click('#fpApply');ready()
            assert 'Matched' in p.inner_text('#fpSizeValue')
        if phone:click('#fpCamera');ready()
        else:assert not p.locator('#fpCamera').is_visible()
        click('#fpPick');ready()
        click('#fpPick');ready()
        assert 'unreadable' in p.inner_text('#fpStatus')
        click('#fpPick');ready()
        assert p.inner_text('#fpKind')=='Your photo'
        assert p.locator('#fpCanvas').evaluate('c=>c.width')==256
        click('#fpSample');ready()
        for w,h in ([(320,638),(844,390),(390,844)] if phone else [(980,680),(1440,900)]):
            p.set_viewport_size(dict(width=w,height=h));capture(str(w))
        if phone:p.evaluate("window.receive({type:'back'})")
        else:p.keyboard.press('Escape')
        p.locator('#fabricTry').wait_for(state='hidden')
        assert p.locator('#fpCanvas').evaluate('c=>c.width')==1
        assert sent.count('slice')==1 and not any(k in sent for k in ('export','catalogue','open','inspect'))
        assert not errors,errors
        print(mode,'passed placement, match reference, cancel, malformed, camera/gallery routing and PNG',flush=True)
    finally:
        if errors:print('Browser errors',errors,flush=True)
        if shots:p.screenshot(path=shots/(mode+'-last.png'))
        engine.terminate();engine.wait();p.close()

with tempfile.TemporaryDirectory() as d,sync_playwright() as pw:
    for mode in ('chromium','android','webkit'):
        folder=Path(d)/mode;folder.mkdir()
        if mode=='android':subprocess.run([sys.executable,root/'android/assemble.py',folder],check=True)
        else:subprocess.run([pages,folder],check=True)
        browser=(pw.webkit if mode=='webkit' else pw.chromium).launch()
        try:exercise(browser,folder,mode)
        finally:browser.close()
