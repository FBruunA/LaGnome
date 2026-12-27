"""Preview actions, persistence, partial playback and project isolation on each layout."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from playwright.sync_api import sync_playwright


root = Path(__file__).resolve().parents[1]
pipeline, pages = [Path(p).resolve() for p in sys.argv[1:3]]
shots = Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if shots:
    shots.mkdir(parents=True, exist_ok=True)


def exercise(browser, folder, mode):
    phone = mode == "android"
    p = browser.new_page(viewport=dict(width=390, height=844) if phone else dict(width=1400, height=950),
                         has_touch=phone, is_mobile=phone, locale="en-US")
    p.set_default_timeout(10000)
    errors, requests, sessions = [], [], []
    p.on("pageerror", lambda e: errors.append(str(e)))
    def ipc(msg):
        kind = msg["type"]
        requests.append(msg)
        if kind == "ready":
            if sessions:
                sessions[-1].stdin.close()
                sessions[-1].wait(timeout=10)
            engine = subprocess.Popen([pipeline, root/"examples/Northern-Lights.loom", folder, folder/"Catalogue"],
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            sessions.append(engine)
            return [json.loads(engine.stdout.readline()) for _ in range(2)]
        if kind not in ("slice", "surface"):
            return []
        engine = sessions[-1]
        print(json.dumps(msg), file=engine.stdin, flush=True)
        return [json.loads(engine.stdout.readline())]
    def click(selector):
        item = p.locator(selector).first
        item.tap() if phone else item.click()
        assert not errors, errors
    def snap(name):
        p.wait_for_timeout(150)
        assert not errors, errors
        if shots:
            p.screenshot(path=shots/(mode+"-"+name+".png"))
        over = p.evaluate("""() => [...document.querySelectorAll(
            '#dialog, #modalBody, #canvasColors, #canvasCaption, .surfaceTitle, .surfaceActions, .stats, #wholePreview'
        )].filter(e => e.getBoundingClientRect().width && e.scrollWidth > e.clientWidth+2)
         .map(e => [e.id||e.className,e.scrollWidth-e.clientWidth])""")
        assert not over, over
    def ready():
        p.locator("#slice:enabled").wait_for(state="attached")
        p.wait_for_timeout(200)
        assert p.inner_text("#stitches") == "9,964" and p.inner_text("#stops") == "5"
        assert not errors, errors
    picker = "#canvasPhone" if phone else "#canvasFabric"
    def color():
        return p.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--fabric-color').trim()")
    def signature():
        return p.locator("#canvas").evaluate("""c=>{
          const a=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
          let n=0; for(let i=0;i<a.length;i+=40)n=(31*n+a[i])|0;return n;
        }""")
    try:
        p.expose_function("runNative", ipc)
        p.add_init_script("window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}")
        p.goto((folder/("studio.html" if phone else "embedded.html")).as_uri())
        ready()
        snap("northern")
        original = signature()
        click(picker)
        snap("chooser")
        click("[data-canvas-color='#345278']")
        signatures = set()
        for kind in ("plain", "cotton", "linen", "knit", "towel", "denim"):
            click("[data-material="+kind+"]")
            p.wait_for_timeout(110)
            signatures.add(signature())
            assert p.get_attribute("[data-material="+kind+"]","aria-pressed") == "true"
        assert len(signatures) == 6 and original not in signatures
        assert "blend in" in p.inner_text("#canvasCaption")
        snap("indigo")
        p.fill("#canvasHex","FFF")
        assert p.is_disabled("#applyCanvas")
        p.fill("#canvasHex","#ffffff")
        assert p.is_enabled("#applyCanvas")
        assert "blend in" in p.inner_text("#canvasCaption")
        click("#cancelCanvas")
        p.wait_for_timeout(220)
        assert signature() == original
        assert not any(m["type"]=="surface" for m in requests)
        click(picker)
        click("[data-material=linen]")
        click("[data-canvas-color='#dec9a7']")
        snap("linen")
        click("#applyCanvas")
        p.wait_for_timeout(200)
        assert color() == "#dec9a7"
        stored = [m for m in requests if m["type"]=="surface"]
        assert len(stored)==1 and stored[0]["surface"]==dict(kind="linen",rgb=[222,201,167])
        assert sum(m["type"]=="slice" for m in requests)==1
        assert not any(m["type"]=="dirty" and m["value"] for m in requests)
        p.reload()
        ready()
        assert color() == "#dec9a7"
        snap("restarted")
        click(picker)
        assert p.get_attribute("[data-material=linen]", "aria-pressed")=="true"
        click("#defaultCanvas")
        click("#applyCanvas")
        assert color() == "#fbfaf4"
        for w,h in ([(320,638),(390,844)] if phone else [(980,680),(1180,789),(1440,900)]):
            p.set_viewport_size(dict(width=w,height=h))
            click(picker)
            click("#mixCanvas summary")
            snap("chooser-"+str(w))
            click("#cancelCanvas")
            p.locator("#seek").evaluate("el=>{el.value='1234';el.dispatchEvent(new Event('input',{bubbles:true}))}")
            assert p.is_visible("#wholePreview") and "12%" in p.inner_text("#wholePreview")
            assert "entire" in p.get_attribute("#export","title")
            snap("progress-"+str(w))
            click("#wholePreview")
            assert p.is_hidden("#wholePreview") and p.is_visible("#stitchTotal")
        assert len(sessions)==2 and sum(m["type"]=="slice" for m in requests)==2
        assert not any(m["type"]=="dirty" and m["value"] for m in requests)
        print(mode,"passed six textures, live contrast, cancel, remember, reset, stitch counts and partial playback",flush=True)
    finally:
        if errors:
            print("Browser errors", errors)
        if shots:
            p.screenshot(path=shots/(mode+"-last.png"))
        for engine in sessions:
            if engine.poll() is None:
                engine.terminate()
            engine.wait()
        p.close()


with tempfile.TemporaryDirectory() as d, sync_playwright() as pw:
    for mode in ("chromium","android","webkit"):
        folder = Path(d)/mode
        folder.mkdir()
        if mode=="android":
            subprocess.run([sys.executable, root/"android/assemble.py", folder], check=True)
        else:
            subprocess.run([pages, folder], check=True)
        browser = (pw.webkit if mode=="webkit" else pw.chromium).launch()
        try:
            exercise(browser,folder,mode)
        finally:
            browser.close()
