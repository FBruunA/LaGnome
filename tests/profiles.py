"""Verify the seven profiles against all twelve fills on the bundled moth.
Run with the paths to the pipeline and pages examples. Requires Playwright WebKit.
"""
from pathlib import Path
import tempfile,subprocess,sys,json
from playwright.sync_api import sync_playwright
exe, pages = [Path(arg).resolve() for arg in sys.argv[1:3]]
with tempfile.TemporaryDirectory() as cur, sync_playwright() as pw:
    base = Path(cur)
    subprocess.run([pages, base], check=True)
    browser=pw.webkit.launch()
    engine=subprocess.Popen([exe,'-',cur],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8")
    read=lambda:json.loads(engine.stdout.readline())
    active=[]
    def run(msg):
        if msg['type']=='ready':return [read(),read()]
        if msg['type'] in ['slice','save']:
            print(json.dumps(msg),file=engine.stdin,flush=True)
            reply=read()
            if msg['type']=='slice':
                assert reply.get('plan') and not reply.get('invalid'),reply.get('message')
                active.append(msg['settings'])
            return [reply]
        return []
    page=browser.new_page(viewport={'width':1360,'height':845},device_scale_factor=1)
    errors=[]
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.expose_function('runNative',run)
    page.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
    page.goto((base/'embedded.html').as_uri())
    page.locator('#export:enabled').wait_for(timeout=9000)
    def select(id,s):
        page.locator('#'+id).select_option(s)
        page.locator('#export:enabled').wait_for(timeout=9000)
        assert not errors,errors
    total=0
    patterns=['tatami','wave','crosshatch','zigzag','scallop','honeycomb','diamond','ripple','grain','herringbone','lattice','steps']
    for profile in ['logo','woven','light','auto','knit','towel']:
        select('profile',profile)
        for pattern in patterns:
            select('pattern',pattern)
            assert page.locator('#profile').input_value()==profile,(profile,pattern)
            assert active[-1]['pattern']==pattern
            assert active[-1]['spacing']==dict(logo=.4,light=.6,woven=.45,knit=.52,towel=.45,auto=.45)[profile]
            total+=1
            if pattern=='wave' and profile=='logo':
                print('Bold logo + Wave',page.locator('#profileHint').inner_text(),page.locator('#stitches').inner_text(),flush=True)
                page.locator('#save').click()
                page.wait_for_function("document.querySelector('#toast').textContent.includes('Project saved')")
                project=Path(cur)/'design.loom'
                doc=json.loads(subprocess.run([exe,project],input='',capture_output=True,check=True,text=True).stdout.splitlines()[1])
                assert doc['settings']==active[-1]
                page.evaluate('d=>window.receive(d)',doc)
                page.locator('#export:enabled').wait_for()
                assert page.locator('#profile').input_value()=='logo'
                assert page.locator('#pattern').input_value()=='wave'
                print('Project save and reopen retained both selections.',flush=True)
        print(profile,'OK',flush=True)
    for pattern in patterns:
        select('profile','auto')
        select('pattern',pattern)
        select('profile','outline')
        assert page.locator('#pattern').is_disabled() and active[-1]['pattern']==pattern
        select('profile','logo')
        assert page.locator('#pattern').is_enabled() and active[-1]['pattern']==pattern
        total+=1
    print('Checks passed for all',total,'profile and pattern combinations.',flush=True)
    engine.terminate()
    browser.close()
