"""Release regression checks. Pass the pipeline and pages examples. Optionally supply a screenshots folder."""
from pathlib import Path
import json, tempfile, subprocess, sys
from playwright.sync_api import sync_playwright
import pyembroidery as embroidery
engine,pages=[Path(n).resolve() for n in sys.argv[1:3]]
screens=Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if screens:screens.mkdir(parents=True,exist_ok=True)

def exercise(browser,mode,folder):
    p=browser.new_page(viewport=dict(width=1280,height=860),locale='en-US')
    p.set_default_timeout(4800)
    errors=[];sent=[];procs=[];initial=None;result=None;out=None
    p.on('pageerror',lambda e:errors.append(str(e)))
    def load(src='-',**kwargs):
        nonlocal initial,out
        if procs:procs[-1].terminate();procs[-1].wait()
        out=folder/str(len(procs));out.mkdir()
        proc=subprocess.Popen([engine,src,out],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding='utf-8')
        procs.append(proc)
        initial=json.loads(proc.stdout.readline())
        image=json.loads(proc.stdout.readline())
        image['settings'].update(**kwargs)
        return image
    def ipc(msg):
        nonlocal result
        sent.append(msg)
        if msg['type']=='ready':return [initial,doc]
        if msg['type'] not in ['slice','save','export']:return []
        proc=procs[-1]
        print(json.dumps(msg),file=proc.stdin,flush=True)
        ans=json.loads(proc.stdout.readline())
        if msg['type']=='slice':result=ans
        return [ans]
    def wait():
        loc('#slice:enabled').wait_for()
        assert not errors,errors
        return next(e['settings'] for e in reversed(sent) if e['type']=='slice')
    def start(src='-',**kw):
        p.evaluate('m=>receive(m)',load(src,**kw))
        return wait()
    def loc(sel):return p.locator(sel).first
    def text(sel):return loc(sel).inner_text()
    def click(sel):loc(sel).click();return wait()
    def select(sel,val):loc(sel).select_option(val);return wait()
    def enter(sel,n):loc(sel).fill(str(n));loc(sel).press('Enter');return wait()
    def snap(name):
        if screens:p.screenshot(path=screens/(mode+'-'+name+'.png'))
    def pt(x,y):
        return p.evaluate("""([x,y])=>{let b=document.querySelector('#canvas').getBoundingClientRect();
        let k=Math.min((b.width-138)/126,(b.height-169)/110);
        return [(b.width+22)/2+k*x,b.y+(b.height+26)/2+k*y]}""",[x,y])
    def drag(x,y,dx,dy):
        p.mouse.move(x,y);p.mouse.down();p.mouse.move(x+dx,y+dy,steps=6)
    def exports():return [e for e in sent if e['type']=='export']
    def check_export():
        loc('#toast').filter(has_text='Exported').wait_for()
        path=out/'design.JEF'
        decoded=embroidery.read_jef(str(path)).stitches
        assert [(x,y) for x,y,c in decoded if c==embroidery.STITCH]==[(t['x'],t['y']) for b in result['plan']['blocks'] for t in b['stitches'] if not t['jump']]
        return sum(c==embroidery.COLOR_CHANGE for x,y,c in decoded)
    try:
        doc=load()
        p.expose_function('runNative',ipc)
        p.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
        p.goto((folder/'embedded.html').as_uri())
        p.locator('#export:enabled').wait_for()
        p.set_viewport_size(dict(width=980,height=680))
        for sel in ['#single','#background','#advanced summary']:
            assert loc(sel).evaluate("e=>e.getBoundingClientRect().bottom<=innerHeight+1")
        snap('compact')
        p.set_viewport_size(dict(width=1280,height=860))
        # Ctrl+E while holding a drag must never reach the bridge.
        drag(*pt(0,0),40,0)
        p.keyboard.press('Control+e');p.keyboard.press('Control+s')
        assert not exports() and not any(e['type']=='save' for e in sent)
        p.mouse.up()
        state=wait();assert state['x']>0
        click('#export');assert exports()[-1]['settings']['x']==state['x'];assert check_export()==4
        start()
        drag(*pt(0,0),46,4);p.keyboard.press('Escape');p.mouse.up()
        assert loc('#x').input_value()=='0'
        loc('#width').fill('64');p.keyboard.press('Control+e');wait()
        check_export();assert len(exports())==2 and exports()[-1]['settings']['width']==64
        start()
        assert enter('#x',100)['x']==18 and '18 mm' in text('#placementNote')
        assert enter('#x','1,5')['x']==1.5
        click('[data-hoop=C]'); assert 'Auto-fit' in text('#placementNote')
        print(mode,'F01 F09 F19 F22 F24')
        start(marks=[100])
        for _ in range(4):click('#zoomIn')
        drag(8,pt(0,0)[1],37,0);p.mouse.up();assert wait()['marks']==[100] and wait()['x']==0
        start('--sampler',marks=[100]);click('[data-view=trace]');click('#skipAreas')
        drag(*pt(-50,-30),72,0);p.mouse.up()
        assert wait()['marks']==[100] and not wait()['exclude']
        click('#home')
        for x in [-42,-14,14,-14]:
            p.mouse.click(*pt(x,-30));p.wait_for_timeout(32)
        assert sorted(wait()['exclude'])==[[0,0],[0,2]],wait()
        click('#undo');assert len(wait()['exclude'])==3
        start('--sampler',exclude=[[0,i] for i in range(1,12)])
        # The twelve-tile sampler's first stitched patch spans 261 tenths
        # after tracing at 0.18 mm per cell. The artwork still spans 90 mm.
        assert '25 × 26.1 mm' in text('#dimensions') and '112 × 90 mm' in text('#dimensions')
        print(mode,'F05 F06 F10 F11')
        before=start('--sampler',marks=[100],exclude=[[0,0]])
        select('#profile','light')
        assert '12 zone styles' in text('.resetList') and '1 skipped area' in text('.resetList')
        snap('retrace');click('#cancelRetrace');assert wait()==before
        select('#profile','light');kept=click('#keepTrace')
        assert kept['cleanup']==.6 and len(kept['zones'])==12 and kept['exclude']==[[0,0]]
        assert loc('#profile').input_value()=='light' and kept['spacing']==.6
        applied=click('#adoptProfile')
        applied=click('#applyProfileAll')
        assert [z['pattern'] for z in applied['zones']]==[z['pattern'] for z in before['zones']]
        assert all(z['spacing']==.6 and z['overrides']==['pattern'] for z in applied['zones'])
        assert click('#undo')==kept
        assert click('#undo')==before
        select('#profile','light');reset=click('#retrace')
        assert not (reset['marks'] or reset['exclude'] or reset['zones'])
        assert '12 zone styles' in text('#revisionText')
        assert click('#revisionUndo')==before
        print(mode,'F02 preserve, cancel, retrace and undo')
        # Two shades of blue and a contrasting center, with disjoint regions.
        fixture=folder/'Blue petals.svg'
        fixture.write_text('<svg xmlns="http://www.w3.org/2000/svg" width="360" height="210">'+''.join(
          f'<ellipse cx="{x}" cy="{y}" rx="33" ry="38" fill="{c}"/>' for x,c in [(50,'#1735a0'),(135,'#16aeef'),(225,'#fc5c48'),(310,'#1735a0')] for y in [55,155])+'</svg>')
        start(fixture,width=90,background=False,colors=3)
        assert len(result['shapes'])==8
        click('#zones')
        colors=sorted(range(3),key=lambda i:-sum(t['source']==i for t in result['shapes']))
        main=colors[0]
        click(f'[data-color="{main}"]')
        assert '4 areas' in text('#zoneTitle')
        style=click('[data-motif-choice=wave]')
        assert len(style['zones'])==4 and all(z['source']==main and z['overrides']==['pattern'] for z in style['zones'])
        snap('blue')
        click('#doneZones'); style=select('#profile','logo')
        assert all(z['spacing']==.4 and z['underlay'] for z in style['zones'])
        click('#zones');click(f'[data-color="{main}"]')
        other=colors[1];click('#multiPick');click(f'[data-color="{other}"]')
        assert '6 areas' in text('#zoneTitle') and loc('#zonePattern').input_value()==''
        style=click('[data-motif-choice=diamond]')
        assert len(style['zones'])==6 and all(z['pattern']=='diamond' for z in style['zones'])
        assert '1.08 mm' in text('#zoneSpacingExplain')
        style=click('#undo');assert len(style['zones'])==4
        click('#multiPick');click(f'[data-color="{main}"]')
        enter('#zoneSpacing','.53');click('#doneZones');select('#profile','woven')
        assert all(z['spacing']==.53 and z['angle']==30 for z in wait()['zones'])
        click('#zones');click(f'[data-color="{main}"]')
        assert all(z['spacing']==.45 for z in click('#inherit-spacing')['zones'])
        click('#lockRecipe');click('#doneZones')
        assert all(z['spacing']==.45 for z in select('#profile','logo')['zones'])
        click('#zones');click(f'[data-color="{main}"]')
        style=click('#linkProfile')
        assert all(z['pattern']=='wave' and z['spacing']==.4 for z in style['zones'])
        click('#previewZone');snap('blue-preview')
        click('#save')
        loc('#filename').filter(has_text='design.loom').wait_for()
        project=out/'Revision B.loom';(out/'design.loom').rename(project)
        assert start(project)==style and text('#filename')=='Revision B.loom'
        click('#export');check_export()
        click('#single');click('#zones')
        assert p.locator('#zoneColors button').count()==3
        click('[data-group=thread]')
        assert p.locator('#zoneColors button').count()==1
        click('[data-color]'); assert '8 areas' in text('#zoneTitle')
        click('[data-group=source]'); click('#zoneList summary')
        loc('#zoneSearch').fill('Wave');click('#selectMatches')
        assert '4 areas' in text('#zoneTitle')
        print(mode,'F08 F12 F21 color, multi-select, field linking, full lock, reopen and decoded stitches')
        start()
        loc('#advanced summary').focus();p.keyboard.press('Space')
        assert loc('#advanced').evaluate('e=>e.open') and loc('#play').get_attribute('title').startswith('Play')
        p.keyboard.press('4')
        assert p.evaluate('document.activeElement.id')=='zoneSearch'
        loc('#zoneSearch').fill('Coral')
        p.keyboard.press('ArrowDown')
        key=loc('[data-pick]').get_attribute('data-pick')
        assert p.evaluate('document.activeElement.dataset.pick')==key
        p.keyboard.press('Space')
        assert wait()['exclude']==[list(map(int,key.split('/')))]
        p.keyboard.press('Space');assert not wait()['exclude']
        p.keyboard.press('Enter');assert loc('#zoneTitle').is_visible()
        assert 'Stitches' in text('#zoneMeasures')
        print(mode,'F07 F15 keyboard-only area skip/restore')
        start()
        enter('#goToStitch',1000);assert click('#mark')['marks']==[1000]
        assert text('#pinCount')=='1 pinned'
        enter('#goToStitch',2000);enter('#goToStitch',1000)
        assert 'Unpin' in text('#mark') and not click('#mark')['marks']
        enter('#goToStitch',3652)
        assert 'Load next Peacock Green' in text('#playheadInfo') and 'Dark Green' in text('#playheadInfo')
        click('[data-panel=sequence]')
        loc('[data-index="1"] [data-act="expand"]').focus();p.keyboard.press('Enter')
        assert p.evaluate('document.activeElement.dataset.act')=='expand'
        click('[data-index="0"] [data-act="change"]');click('[data-thread="10"]')
        click('[data-index="1"] [data-act="more"]')
        enter('#goToStitch',100);multi=click('#mark')
        click('[data-panel=setup]');click('#single')
        assert text('#layerCount')=='5 layers' and text('#threads')=='1' and text('#stops')=='0'
        click('#singleChoice');click('[data-thread="1"]')
        click('#save')
        loc('#filename').filter(has_text='design.loom').wait_for()
        start(out/'design.loom')
        assert click('#single')==multi
        print(mode,'F04 F13 F14 F20 F23 F25 exact stitch, focus, boundary and palette round trip')
        # Prepare green, red, green with the middle layer empty.
        start()
        order=[dict(source=i,thread=t,enabled=True,pause=False,stops=0) for i,t in enumerate([10,11,10])]
        start(fixture,width=90,colors=3,background=False,order=order)
        excluded=[[t['source'],t['region']] for t in result['shapes'] if t['source']==1]
        start(fixture,width=90,colors=3,background=False,order=order,exclude=excluded)
        click('[data-panel=sequence]');click('[data-index="2"] [data-act="expand"]')
        assert 'Empty' in text('[data-index="1"]') and 'Joins 1' in text('[data-index="2"]')
        assert text('#stops')=='0'
        click('#export');assert check_export()==0
        click('[data-act=pause]');assert text('#stops')=='1'
        click('[data-view=trace]');click('#includeAll');assert text('#stops')=='2'
        print(mode,'F03 skipped middle layer, manual pause, restored layers')
        start()
        loc('#width').focus()
        p.evaluate("receive({type:'busy',message:'Opening…'})")
        p.keyboard.type('70');p.keyboard.press('Enter')
        assert wait()['width']==90 and p.evaluate("document.querySelector('main').inert")
        p.evaluate("receive({type:'cancel'})")
        assert p.evaluate("!document.querySelector('main').inert")
        p.evaluate("receive({type:'error',fallback:true,message:'Bad file'})")
        start()
        assert loc('#startupError').is_visible()
        start(fixture)
        assert not loc('#startupError').is_visible() and not errors,errors
        print(mode,'F16 F26 busy guard, persistent recovery')
    finally:
        if procs:procs[-1].terminate();procs[-1].wait()
        p.close()
with tempfile.TemporaryDirectory() as temp,sync_playwright() as pw:
    for mode in ('chromium','webkit'):
        base=Path(temp)/mode;base.mkdir()
        subprocess.run([pages,base],check=True)
        browser=getattr(pw,mode).launch()
        try:exercise(browser,mode,base)
        finally:browser.close()
