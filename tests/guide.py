"""Test the complete inlined HTML returned by the Rust app, plus standalone guide.
Pass pipeline and pages binaries, then optional directory for screenshots.
"""
from pathlib import Path
import tempfile,subprocess,sys,json
from playwright.sync_api import sync_playwright
pipeline,pages=[Path(v).resolve() for v in sys.argv[1:3]]
dest=Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if dest: dest.mkdir(exist_ok=True,parents=True)

def current_chapter(page, chapter):
    """The selected chapter and the heading in the reading area must agree."""
    page.wait_for_function("""id=>{
        const reader=document.querySelector('#book .reading');
        const top=getComputedStyle(reader).overflowY==='visible'
            ? document.querySelector('#book .side').getBoundingClientRect().bottom
            : reader.getBoundingClientRect().top;
        const current=document.querySelectorAll('#book [aria-current=true]');
        const heading=document.getElementById(id).querySelector('h1').getBoundingClientRect();
        return current.length===1 && current[0].dataset.go===id &&
            document.querySelector('#guideChapter').value===id &&
            heading.height>0 && heading.top>=top && heading.bottom<=window.innerHeight;
    }""",arg=chapter)

def search_checks(page):
    search=page.locator('#manualSearch')
    matches=page.locator('#guideMatches')
    for query in ['broken thread','THREAD breaks','my thread keeps breaking','snapped thread']:
        search.fill(query)
        assert page.locator('#book article:visible h3').all_text_contents()==['Thread breaks or runs out'],query
        assert matches.inner_text()=='1 answer'
        current_chapter(page,'ch-fix')
    for query in ['puckers','Puckering','puckered fabric']:
        search.fill(query)
        assert page.locator('#book section:visible').count()==1
        assert 'fabric puckers' in page.locator('#ch-fix article:visible h3').inner_text()
    search.fill('Troubleshooting   NEEDLE')
    assert matches.inner_text()=='2 answers'
    assert page.locator('#ch-fix article:visible').count()==2
    assert page.locator('#guideChapter option').count()==1
    current_chapter(page,'ch-fix')
    search.fill('unpin')
    pause=page.locator('#ch-threads article:visible').inner_text()
    assert 'Go to stitch' in pause and 'Return to the pinned stitch and choose Unpin.' in pause
    assert 'Test extra pauses on scrap.' in pause
    current_chapter(page,'ch-threads')
    for query, answer in [('denim','Apply to canvas'),('mockup','Match a known size'),
            ('loombook','LaGnome-Starter.loombook'),('herringbone','Pattern size'),
            ('draft','unexpected exit')]:
        search.fill(query)
        assert answer.lower() in page.locator('#book .reading').inner_text().lower(),query
    search.fill('xyznoresult')
    assert page.locator('#noGuide').is_visible()
    assert page.locator('#book section:visible').count()==0
    assert page.locator('#book [aria-current=true]').count()==0
    assert matches.inner_text()=='0 answers'
    page.locator('#clearGuide').click()
    assert search.input_value()=='' and search.evaluate('el=>el===document.activeElement')
    assert page.locator('#book section:visible').count()==8
    current_chapter(page,'ch-first')

def phone_checks(page, name):
    page.set_viewport_size(dict(width=390,height=844))
    page.reload()
    current_chapter(page,'ch-first')
    picker=page.locator('#guideChapter')
    picker.select_option('ch-transfer')
    current_chapter(page,'ch-transfer')
    if dest:page.screenshot(path=dest/f'{name}-guide-phone.png')
    page.evaluate("window.scrollBy(0,document.querySelector('#ch-transfer').offsetHeight)")
    current_chapter(page,'ch-sew')
    picker.select_option('ch-transfer')
    for width in [720,721,390]:
        page.set_viewport_size(dict(width=width,height=844))
        current_chapter(page,'ch-transfer')
        assert picker.is_visible()==(width<=720)
        assert page.evaluate('document.body.scrollWidth<=window.innerWidth')
        if width==721:
            page.locator('#book [data-go=ch-fix]').click()
            current_chapter(page,'ch-fix')
            page.locator('#book [data-go=ch-transfer]').click()
            current_chapter(page,'ch-transfer')
    picker.select_option('ch-refs')
    current_chapter(page,'ch-refs')
    search_checks(page)

with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    subprocess.run([pages,tmp],check=True)
    for name in ['webkit','chromium']:
        browser=getattr(pw,name).launch(headless=True)
        for standalone in [False,True]:
            page=browser.new_page(viewport={'width':1360,'height':845})
            page.set_default_timeout(5000)
            errors=[]; console=[]; links=[]
            page.on('pageerror',lambda e: errors.append(str(e)))
            page.on('console',lambda m: console.append(m.text) if m.type=='error' else None)
            engine=subprocess.Popen([pipeline,'-'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8")
            read=lambda:json.loads(engine.stdout.readline())
            def run(msg):
                if msg['type']=='ready':return [read(),read()]
                if msg['type']=='reference':links.append(msg['index'])
                if msg['type']=='slice':
                    print(json.dumps(msg),file=engine.stdin,flush=True)
                    return [read()]
                return []
            page.expose_function('runNative',run)
            page.add_init_script('window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}')
            path=Path(tmp)/('LaGnome-350E-Guide.html' if standalone else 'embedded.html')
            page.goto(path.as_uri())
            page.wait_for_timeout(450)
            assert not errors and not console,(errors,console)
            if not standalone:
                page.locator('#export:enabled').wait_for()
                if dest:page.screenshot(path=dest/f'{name}-desktop.png')
                page.locator('#guide').click()
                page.locator('#manual[open]').wait_for()
            if dest:page.screenshot(path=dest/f'{name}-guide-{standalone}.png')
            assert page.locator('#book .identity img').evaluate('el=>el.naturalWidth>0')
            for size in [(1360,845),(980,680)]:
                page.set_viewport_size(dict(width=size[0],height=size[1]))
                page.wait_for_timeout(80)
                assert page.locator('#book .reading').evaluate('el=>el.scrollWidth<=el.clientWidth+1')
                for btn in page.locator('#book button[data-go]').all():
                    btn.click()
                    current_chapter(page,btn.get_attribute('data-go'))
            page.locator('#book [data-go=ch-transfer]').click()
            page.locator('#book .reading').evaluate("el=>el.scrollBy(0,document.querySelector('#ch-transfer').offsetHeight)")
            current_chapter(page,'ch-sew')
            search_checks(page)
            if not standalone:
                page.locator('#book [data-go=ch-refs]').click()
                page.locator('#book a').first.click()
                page.wait_for_timeout(50)
                assert links==[0],links
                page.locator('#closeBook').click()
                page.locator('#manual').wait_for(state='hidden')
                page.keyboard.press('F1')
                page.locator('#manual[open]').wait_for()
                current_chapter(page,'ch-first')
                page.keyboard.press('Escape')
                page.locator('#manual').wait_for(state='hidden')
            else:
                phone_checks(page,name)
            assert not errors and not console,(errors,console)
            page.close()
            engine.terminate()
            print(name,'standalone' if standalone else 'embedded','passed')
        browser.close()
