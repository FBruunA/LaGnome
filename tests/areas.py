"""Cross-platform area review, project round-trip, simplification and JEF regression."""
import json, subprocess, sys, tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright
import pyembroidery as emb

root=Path(__file__).resolve().parents[1]
pipeline,pages=[Path(s).resolve() for s in sys.argv[1:3]]
dest=Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if dest:dest.mkdir(parents=True,exist_ok=True)

def exercise(browser,folder,mode):
    phone=mode=='android'
    p=browser.new_page(viewport=dict(width=390,height=818) if phone else dict(width=1180,height=820),has_touch=phone,is_mobile=phone)
    p.set_default_timeout(6500)
    errors=[];sent=[];last={}
    p.on('pageerror',lambda e: errors.append(str(e)))
    logo=folder/'Parts.svg'
    dots=''.join(f'<circle cx="{x}" cy="14" r="2" fill="#1342ad"/>' for x in range(12,241,16))
    logo.write_text('<svg width="260" height="180" xmlns="http://www.w3.org/2000/svg"><rect width="260" height="180" fill="white"/>'+dots+
        '<rect x="15" y="40" width="100" height="125" rx="14" fill="#1342ad"/><circle cx="65" cy="102" r="24" fill="white"/><rect x="155" y="42" width="75" height="120" fill="#e54020"/></svg>')
    proc=subprocess.Popen([pipeline,logo,folder],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    init=json.loads(proc.stdout.readline());doc=json.loads(proc.stdout.readline())
    assert doc['settings']['background'] and doc['settings']['precise_trace']
    def ipc(msg):
        if msg['type']=='ready':return [init,doc]
        if msg['type'] not in ['slice','inspect','save','export','svg']:return []
        sent.append(msg)
        print(json.dumps(msg),file=proc.stdin,flush=True)
        result=json.loads(proc.stdout.readline())
        if msg['type']=='slice':last.clear();last.update(result)
        return [result]
    def wait():
        p.locator('#slice:enabled').wait_for(state='attached')
        assert not errors,errors
        return next(x['settings'] for x in reversed(sent) if x['type']=='slice')
    def click(s):
        el=p.locator(s).first
        if phone:el.tap()
        else:el.click()
        return wait()
    def snap(name):
        if dest:p.screenshot(path=dest/(mode+'-'+name+'.png'))
    try:
        p.expose_function('runNative',ipc)
        p.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
        p.goto((folder/('studio.html' if phone else 'embedded.html')).as_uri())
        wait();click('[data-view=trace]');snap('trace')
        assert sum(t['background'] and t['excluded'] for t in last['shapes'])==1
        click('#originalTrace');click('#originalTrace')
        click('#edgeAreas');assert click('#restoreZone')['keep_background']==[0]
        assert click('#skipZone')['keep_background']==[]
        click('#clearPick');click('#simplify');click('[data-clean="3"]')
        p.locator('#applySimple:enabled').wait_for()
        snap('simpler')
        assert 'fewer' in p.locator('#inspectNote').inner_text()
        click('#pickSmall')
        assert len(click('#skipZone')['exclude'])==15
        click('#undo');click('#clearPick');click('#simplify');click('[data-clean="3"]')
        assert click('#applySimple')['cleanup']==3
        assert len(last['shapes'])==4,len(last["shapes"])
        click('#undo');assert len(last['shapes'])==19
        click('#redo')
        red=next(t for t in last['shapes'] if t['rgb'][0]>180 and t['rgb'][1]<120)
        swatch=f'[data-color="{red["source"]}"]'
        click(swatch);click('#areaColor');s=click('[data-thread="6"]')
        assert len(s['area_threads'])==1 and last['plan']['blocks'][-1]['thread']==6
        snap('picked')
        s=click('#outlineZone')
        assert len(s['outline_areas'])==1 and last['plan']['blocks'][-1]['thread']==1
        click('#doneSheet' if phone else '#doneZones')
        click('#dock [data-panel=setup]' if phone else '[data-panel=setup]')
        s=click('#blackOutline');assert s['black_outline'] and not s['outline_areas']
        click('#doneSheet' if phone else '[data-view=stitches]');snap('outline')
        assert last['plan']['blocks'][-1]['thread']==1
        for kind in ['save','svg','export']: assert ipc({'type':kind,'settings':s})[0]['type']=='success'
        reopened=subprocess.run([pipeline,folder/'design.loom'],input=json.dumps({'type':'slice','settings':s,'id':42})+'\n',text=True,capture_output=True,check=True)
        _,image,result=map(json.loads,reopened.stdout.splitlines())
        assert image['settings']['area_threads']==s['area_threads'] and image['settings']['black_outline']
        assert result['plan']==last['plan']
        decoded=emb.read_jef(str(folder/'design.JEF')).stitches
        assert [(x,y) for x,y,c in decoded if c==emb.STITCH]==[(t['x'],t['y']) for b in last['plan']['blocks'] for t in b['stitches'] if not t['jump']]
        assert sum(c==emb.COLOR_CHANGE for _,_,c in decoded)==len(last['plan']['blocks'])-1
        print(mode,'19 → 4 areas, background, skips, color, outline, reopened project and JEF passed',flush=True)
    finally:
        if errors:print(errors)
        p.close();proc.terminate();proc.wait()
with tempfile.TemporaryDirectory() as d,sync_playwright() as pw:
    for mode in ('android','chromium','webkit'):
        folder=Path(d)/mode;folder.mkdir()
        if mode=='android':subprocess.run([sys.executable,root/'android/assemble.py',folder],check=True)
        else:subprocess.run([pages,folder],check=True)
        browser=(pw.webkit if mode=='webkit' else pw.chromium).launch()
        try:exercise(browser,folder,mode)
        finally:browser.close()
