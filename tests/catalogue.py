"""Catalogue round trips through the real Rust store and embedded UI.
Pass pipeline and pages executables, then an optional screenshot directory.
"""
from pathlib import Path
import json, shutil, subprocess, sys, tempfile
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
pipeline, pages = [Path(p).resolve() for p in sys.argv[1:3]]
shots = Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if shots:
    shots.mkdir(parents=True,exist_ok=True)

def exercise(browser, folder, mode):
    phone=mode=='android'
    p=browser.new_page(viewport=dict(width=390,height=818) if phone else dict(width=1200,height=820),
                       is_mobile=phone,has_touch=phone,locale='en-US')
    p.set_default_timeout(10000)
    errors=[]
    p.on('pageerror',lambda e: errors.append(str(e)))
    previous=folder/'previous'
    previous.mkdir()
    original=root/'android/assets/Blue-Garden.loom'
    shutil.copyfile(original,previous/'Blue Garden.loom')
    (previous/'damaged.loom').write_bytes(b'corrupt')
    for sample,filename in [('--mascot','LaGnome'),('--sampler','Stitch sampler')]:
        proc=subprocess.Popen([pipeline,sample,previous],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
        proc.stdout.readline()
        image=json.loads(proc.stdout.readline())
        print(json.dumps(dict(type='save',settings=image['settings'])),file=proc.stdin,flush=True)
        assert json.loads(proc.stdout.readline())['saved']
        proc.stdin.close()
        proc.wait()
        (previous/'design.loom').rename(previous/(filename+'.loom'))
    engine=subprocess.Popen([pipeline,'-',folder,folder/'Catalogue'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    init,doc=[json.loads(engine.stdout.readline()) for _ in range(2)]
    last={}
    cancel=False
    def ipc(msg):
        if msg['type']=='ready':return [init,doc]
        if msg['type'] not in ['slice','catalogue','export','save']:return []
        if msg.get('action')=='open' and cancel:return [{'type':'cancel'}]
        print(json.dumps(msg),file=engine.stdin,flush=True)
        reply=json.loads(engine.stdout.readline())
        if msg['type']=='slice':last.update(msg['settings'])
        return [reply]
    def click(selector):
        item=p.locator(selector).first
        if phone:item.tap()
        else:item.click()
        if errors:raise AssertionError(errors)
    def loaded(count):
        p.locator('#library[aria-busy=false]').wait_for()
        p.wait_for_function('n=>document.querySelectorAll(".designTile").length===n',arg=count)
        p.wait_for_function('()=>Array.from(document.querySelectorAll("[data-thumb]")).every(el=>el.naturalWidth>0)')
        assert not errors,errors
    def capture(name):
        p.wait_for_timeout(120)
        if shots:p.screenshot(path=shots/(mode+'-'+name+'.png'))
        over=p.evaluate("""()=>[...document.querySelectorAll('#library,#catalogueTools,.catalogueBar,.designTile,#designCards,.toolbar,#catalogueFoot')].filter(el=>el.clientWidth && el.scrollWidth-el.clientWidth>2).map(el=>[el.className||el.id,el.scrollWidth-el.clientWidth])""")
        assert not over,over
    def show():
        if phone:click('#files');click('#myDesigns')
        else:click('#catalogue')
        p.locator('#library[aria-busy=false]').wait_for()
    try:
        p.expose_function('runNative',ipc)
        p.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
        p.goto((folder/('studio.html' if phone else 'embedded.html')).as_uri())
        p.locator('#slice:enabled').wait_for(state='attached')
        click('#dock [data-panel=setup]' if phone else '.tabs [data-panel=setup]')
        click('#blackOutline')
        p.locator('#slice:enabled').wait_for(state='attached')
        if phone:click('#doneSheet')
        assert last['black_outline']
        show();loaded(0);capture('empty')
        click('#saveDesign')
        p.fill('#designName','Luna moth')
        click('#confirmDesign');loaded(1)
        click('#importDesigns');loaded(4)
        assert '1 skipped' in p.inner_text('#catalogueStatus')
        click('#importDesigns');loaded(4)
        assert 'already' in p.inner_text('#catalogueStatus')
        click('[aria-label="Favorite Blue Garden"]');loaded(4)
        p.locator('#catalogueSort').select_option('name')
        capture('full')
        for w,h in ([(320,620),(860,390),(768,1000),(390,818)] if phone else [(980,680),(1440,920),(1200,820)]):
            p.set_viewport_size(dict(width=w,height=h));capture(str(w))
        click('#onlyFavorites');loaded(1)
        assert 'Blue Garden' in p.inner_text('#designCards')
        click('#backupDesigns')
        p.locator('#backupScope').select_option('1')
        capture('backup')
        click('#saveBook');loaded(1)
        assert 'Backed up 1' in p.inner_text('#catalogueStatus')
        book=folder/'designs.loombook'
        assert book.read_bytes()[:12]==b'LGBOOK\0\1\1\0\0\0'
        book.rename(folder/'one.loombook')
        click('#backupDesigns');click('#saveBook');loaded(1)
        assert 'Backed up 4' in p.inner_text('#catalogueStatus')
        assert book.read_bytes()[:12]==b'LGBOOK\0\1\4\0\0\0'
        p.locator('#hoopFilter').select_option('C');loaded(0)
        click('#clearFilters');loaded(4)
        p.fill('#findDesign','moth');loaded(1)
        click('[data-options]');click('#renameCopy')
        p.fill('#designName','Møth & leaves')
        click('#confirmDesign');loaded(1)
        assert 'Møth & leaves' in p.inner_text('#designCards')
        click('#automaticDesigns');loaded(1)
        assert not p.is_checked('#automaticDesigns')
        click('#closeLibrary');show();loaded(4)
        assert not p.is_checked('#automaticDesigns')
        click('#automaticDesigns');loaded(4)
        cancel=True
        click('[aria-label="Open Blue Garden"]');loaded(4)
        assert last['black_outline']
        cancel=False
        (previous/'Blue Garden.loom').unlink()
        click('[aria-label="Open Blue Garden"]')
        p.locator('#library').wait_for(state='hidden')
        p.locator('#slice:enabled').wait_for(state='attached')
        assert not last['black_outline'] and p.inner_text('#stitches')=='6,069'
        show();loaded(4)
        click('[aria-label="Options for Stitch sampler"]');click('#deleteCopy');click('#backDesign');loaded(4)
        click('[aria-label="Options for Stitch sampler"]');click('#deleteCopy');click('#confirmDesign');loaded(3)
        assert (previous/'Stitch sampler.loom').exists()
        for old in previous.iterdir():old.rename(folder/old.name)
        book.rename(previous/'transfer.loombook')
        click('#importDesigns');loaded(4)
        assert '1 added' in p.inner_text('#catalogueStatus') and '3 already' in p.inner_text('#catalogueStatus')
        assert 'Møth & leaves' in p.inner_text('#designCards')
        p.fill('#findDesign','møth');loaded(1)
        click('[data-open]');p.locator('#library').wait_for(state='hidden')
        p.locator('#slice:enabled').wait_for(state='attached')
        assert last['black_outline']
        assert not errors,errors
        print(mode,'passed catalogue workflow, settings round trip, cancel, filters, import and removal',flush=True)
    finally:
        engine.terminate();engine.wait();p.close()
with tempfile.TemporaryDirectory() as d,sync_playwright() as pw:
    for mode in ('chromium','android','webkit'):
        folder=Path(d)/mode;folder.mkdir()
        if mode=='android':subprocess.run([sys.executable,root/'android/assemble.py',folder],check=True)
        else:subprocess.run([pages,folder],check=True)
        browser=(pw.webkit if mode=='webkit' else pw.chromium).launch()
        try:exercise(browser,folder,mode)
        finally:browser.close()
