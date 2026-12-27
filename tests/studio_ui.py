"""Exercise the desktop studio through both browser engines and the Rust pipeline.

Run after building the release examples:
    python tests/studio_ui.py target/release/examples/pipeline target/release/examples/pages
The browser is offline. Native save dialogs and the OS recovery prompt are simulated.
"""
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

from playwright.sync_api import sync_playwright


pipeline, pages = (Path(s).resolve() for s in sys.argv[1:3])
pictures = Path(sys.argv[3]).resolve() if len(sys.argv)>3 else None
if pictures:
    pictures.mkdir(parents=True, exist_ok=True)


def check_printable(p, path, mode, blocks, label):
    sheet = p.context.new_page()
    requests = []
    sheet.on("request", lambda r: requests.append(r.url))
    sheet.goto(path.as_uri())
    assert all(url.startswith(("file:", "data:")) for url in requests), requests
    assert sheet.locator("script,iframe,object,a[href],link[href]").count() == 0
    assert sheet.locator("tbody tr").count() == len(blocks)
    expected_start = 0
    for i, block in enumerate(blocks):
        row = sheet.locator("tbody tr").nth(i)
        assert int(row.get_attribute("data-thread")) == block["thread"]
        assert int(row.get_attribute("data-start")) == expected_start
        n = sum(not s["jump"] for s in block["stitches"])
        assert row.locator(".amount").inner_text() == f"{n:,}"
        same = i and block["thread"] == blocks[i-1]["thread"]
        assert ("Keep spool" in row.inner_text()) == bool(same)
        path_d = "".join(("M" if s["jump"] else "L")+f"{s['x']} {s['y']}" for s in block["stitches"])
        assert sheet.locator(f'[data-section="{i+1}"]').get_attribute("d") == path_d
        expected_start += n
    assert sheet.locator("header img").evaluate("img=>img.naturalWidth>0")
    for width in (360, 800):
        sheet.set_viewport_size({"width":width, "height":1040})
        assert sheet.evaluate("document.body.scrollWidth <= innerWidth"), (mode,width)
    if pictures:
        sheet.screenshot(path=pictures / f"{mode}-{label}.png", full_page=True)
    if mode == "chromium":
        for paper in ("A4", "Letter"):
            pdf = sheet.pdf(format=paper)
            if pictures:
                (pictures/f"{label}-{paper}.pdf").write_bytes(pdf)
            assert len(re.findall(rb"/Type\s*/Page\b",pdf)) == 1, (label,paper)
    sheet.close()



def check(browser, mode, root, engine):
    context = browser.new_context(viewport={"width": 1360, "height": 845}, locale="en-US", offline=True)
    p = context.new_page()
    p.set_default_timeout(7000)
    init, doc = (json.loads(engine.stdout.readline()) for _ in range(2))
    sent, errors, plans = [], [], []
    p.on("pageerror", lambda error: errors.append(str(error)))

    def ipc(msg):
        sent.append(msg)
        if msg["type"] == "ready":
            return [init, doc]
        if msg["type"] in ("slice", "inspect", "save", "sheet"):
            print(json.dumps(msg), file=engine.stdin, flush=True)
            result = json.loads(engine.stdout.readline())
            if msg["type"] == "slice":
                plans.append(result)
            return [result]
        return []

    def latest(kind):
        return next(request for request in reversed(sent) if request["type"] == kind)

    def ready():
        p.locator("#slice:enabled").wait_for()
        assert not errors, errors
        assert plans[-1].get("plan"), plans[-1].get("message")
        return latest("slice")["settings"]

    def click(selector):
        p.locator(selector).first.click()
        return ready()

    def enter(selector, value):
        p.fill(selector, str(value))
        p.press(selector, "Enter")
        return ready()

    def snap(name):
        if pictures:
            p.screenshot(path=pictures / f"{mode}-{name}.png")

    p.expose_function("runNative", ipc)
    p.add_init_script("window.ipc={postMessage:s=>runNative(JSON.parse(s)).then(r=>r.forEach(window.receive))}")
    p.goto((root/"embedded.html").as_uri())
    p.locator("#export:enabled").wait_for()
    initial = ready()
    assert p.is_visible("#browsePatterns .tryFillLabel")
    assert p.is_visible("#open .openArtwork")
    assert "automatically" in p.get_attribute("#slice","title")
    assert p.inner_text("#canvasFabric") == "Canvas"

    # Include the widths just either side of the condensed toolbar.
    for width, height in ((980,680), (1024,768), (1151,720), (1210,768), (1291,845), (1350,845), (1461,910), (1360,845)):
        p.set_viewport_size({"width":width, "height":height})
        assert p.evaluate("""() => {
            const node=selector=>document.querySelector(selector);
            const left=node('#viewmode').getBoundingClientRect();
            const right=node('.toggles').getBoundingClientRect();
            const switches=['single','background','blackOutline'].map(s=>node('#'+s).getBoundingClientRect().right);
            return left.right+3<=right.left && node('#filename').clientWidth>=58 &&
              Math.max(...switches)-Math.min(...switches)<1.5 &&
              [...document.querySelectorAll('#hoops button')].every(b=>b.scrollWidth<=b.clientWidth+1) &&
              ['.toolbar','.stats','.controls','.tabs','#setup'].every(s=>node(s).scrollWidth<=node(s).clientWidth+1);
        }"""), (mode, width)
    snap("preview")

    # The rail and the run sheet index sewn sections, including a same-spool pin.
    blocks = plans[-1]["plan"]["blocks"]
    count = lambda block: sum(not s["jump"] for s in block["stitches"])
    assert p.locator("[data-step]").count() == len(blocks)
    click("[data-step='0']")
    assert int(p.input_value("#goToStitch")) == count(blocks[0])
    click("[data-all-steps]")
    assert int(p.input_value("#goToStitch")) == sum(map(count, blocks))
    enter("#goToStitch", 100)
    pinned = click("#mark")
    assert pinned["marks"] == [100]
    click("#openSheet")
    assert p.locator(".planRow").count() == len(blocks)+1
    assert "Keep this spool" in p.inner_text('[data-seek="100"]')
    snap("sheet")
    click('[data-seek="100"]')
    assert p.input_value("#goToStitch") == "100"
    click("[data-panel=sequence]")
    click("#showSheet")
    click("#saveSheet")
    p.locator("#toast").filter(has_text="Saved run sheet").wait_for()
    assert latest("sheet")["settings"] == pinned
    assert latest("dirty")["value"]
    sheet = (root/"design.html").rename(root/"pinned.html")
    check_printable(p, sheet, mode, plans[-1]["plan"]["blocks"], "pinned")
    click("[data-panel=setup]")
    assert click("#undo") == initial
    print(mode, "Thread rail, automatic changes, pause, run sheet and printable file")

    # Preview-only operations leave the document and machine path untouched.
    before = len(plans)
    click("#canvasFabric")
    assert p.locator("[data-material]").count() == 6
    click("[data-material=denim]")
    p.fill("#canvasHex", "xxx")
    assert p.is_disabled("#applyCanvas")
    p.fill("#canvasHex", "14223A")
    assert p.is_enabled("#applyCanvas")
    click("#applyCanvas")
    swatch = "()=>getComputedStyle(document.documentElement).getPropertyValue('--fabric-color').trim()"
    assert p.evaluate(swatch) == "#14223a"
    click("#canvasFabric")
    click("[data-material=linen]")
    click("#mixCanvas summary")
    p.press("[data-rgb='0']", "ArrowRight")
    assert p.input_value("#canvasHex").lower() == "#15223a"
    click("#matchProfile")
    assert p.get_attribute("[data-material=cotton]","aria-pressed") == "true"
    click("#cancelCanvas")
    assert p.evaluate(swatch) == "#14223a"
    click("#compare")
    assert p.is_visible("#splitHandle") and p.is_hidden("#runSteps")
    p.press("#splitHandle", "Shift+ArrowLeft")
    p.locator('#splitHandle[aria-valuenow="40"]').wait_for()
    handle=p.locator("#splitHandle").bounding_box()
    x,y=handle["x"]+16,handle["y"]+handle["height"]/2
    p.mouse.move(x,y)
    p.mouse.down()
    p.mouse.move(x+180,y)
    p.mouse.up()
    p.locator('#splitHandle:not([aria-valuenow="40"])').wait_for()
    assert int(p.get_attribute("#splitHandle","aria-valuenow")) > 50
    snap("compare")
    p.keyboard.press("Escape")
    assert p.is_hidden("#splitHandle")
    click("#canvasFabric")
    click("#defaultCanvas")
    click("#applyCanvas")
    assert p.evaluate(swatch) == "#fbfaf4"
    assert len(plans) == before and not latest("dirty")["value"]
    print(mode, "Fabric picker, custom color, comparison and clean document")

    click("#profileGuide")
    assert p.locator("[data-profile-choice]").count() == 7
    snap("profiles")
    click("[data-profile-choice=logo]")
    click("#browsePatterns")
    assert p.locator("[data-fill-choice]").count() == 12
    snap("patterns")
    selected = click("[data-fill-choice=herringbone]")
    assert selected["spacing"] == .4 and selected["pattern"] == "herringbone"
    assert p.input_value("#scale") == "100"
    assert enter("#scale", 181)["scale"] == 180
    assert enter("#scale", 45)["scale"] == 60
    assert enter("#scale", 135)["scale"] == 135
    assert p.input_value("#profile") == "logo"
    click("#zones")
    p.locator("#zoneColors [data-color]").first.hover()
    p.locator("#viewHint").filter(has_text="Select to edit together").wait_for()
    click("#zoneColors [data-color]")
    assert p.input_value("#zoneScale") == "135"
    click("[data-motif-choice=wave]")
    local = enter("#zoneScale", 100)
    assert local["zones"]
    assert all("scale" in z["overrides"] and z.get("scale",100)==100 for z in local["zones"])
    inherited=click("#inherit-scale")["zones"]
    assert inherited and all(z["scale"]==135 for z in inherited)
    click("[data-motif-choice=lattice]")
    assert p.is_hidden("#zoneScale")
    click("[data-motif-choice=steps]")
    assert p.input_value("#zoneScale") == "135"
    p.set_viewport_size({"width":980, "height":680})
    assert p.inner_text("#clearPick") == "Deselect"
    p.locator("#zonePanel").evaluate("panel=>panel.scrollTop=panel.scrollHeight")
    assert p.locator("#finishZone").evaluate("""button=>{
        const b=button.getBoundingClientRect(), panel=document.getElementById('zonePanel').getBoundingClientRect();
        return b.top>=panel.top-1 && b.bottom<=panel.bottom+1 &&
          document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)?.closest('button')===button;
    }""")
    snap("selection")
    click("#finishZone")
    assert p.get_attribute("[data-panel=setup]", "aria-pressed") == "true"
    assert p.get_attribute("[data-view=stitches]", "aria-pressed") == "true"
    assert p.evaluate("document.activeElement?.dataset.panel === 'setup'")
    click("#zones")
    click("#zoneList summary")
    click("#zoneList [data-pick]")
    assert p.is_visible("#sameColor")
    # Reserve classic scrollbar space, then stress the widest allowed group label.
    overflow = p.locator("#sameColor").evaluate("""button=>{
        const panel=document.getElementById("zonePanel"), label=button.textContent;
        panel.style.paddingRight="17px";
        button.textContent="Select color · 24000";
        const clipped=[...panel.querySelectorAll('.selectionActions button,#patternTiles button')].filter(
          b=>b.scrollWidth>b.clientWidth+1 || b.scrollHeight>b.clientHeight+1).map(b=>b.innerText);
        button.textContent=label;
        panel.style.paddingRight="";
        return clipped;
    }""")
    assert not overflow, (mode, overflow)
    click("#clearPick")
    assert p.is_hidden("#zoneSelection")
    click("#doneZones")
    p.set_viewport_size({"width":1360, "height":845})
    click("#quickSimplify")
    p.locator("#afterCount").filter(has_text="area").wait_for()
    click("#leaveSimple")
    print(mode, "Profiles, motif gallery, size limits, zone inheritance and cleanup")

    p.evaluate("d=>receive(d)", {**doc, "settings":{**initial, "marks":list(range(100,800,100))}})
    ready()
    assert p.locator("[data-step]").count() == 12
    click("#openSheet")
    click("#saveSheet")
    p.locator("#toast").filter(has_text="Saved run sheet").wait_for()
    check_printable(p, root/"design.html", mode, plans[-1]["plan"]["blocks"], "twelve")
    print(mode, "Twelve-section run sheet")

    # Older projects stay on their original trace until upgraded intentionally.
    p.evaluate("d=>receive(d)", {**doc, "demo":False, "recovered":True})
    assert not ready().get("adaptive_trace")
    assert p.is_hidden("#browsePatterns .tryFillLabel")
    assert p.is_visible("#browsePatterns .patternsLabel")
    assert latest("dirty")["value"] and "Recovered" in p.inner_text("#toast")
    click("#zones")
    upgraded=click("#upgradeTrace")
    assert upgraded["precise_trace"] and upgraded["adaptive_trace"]
    assert p.is_hidden("#upgradeTrace")
    assert click("#undo")==initial and latest("dirty")["value"]
    click("#save")
    p.locator("#filename:not(.dirty)").wait_for()
    assert not latest("dirty")["value"]
    assert not errors, errors
    print(mode, "Opt-in adaptive trace and recovery save")


with sync_playwright() as pw:
    for mode in ("chromium", "webkit"):
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder)
            subprocess.run([pages,root], check=True)
            engine=subprocess.Popen([pipeline,"-",root], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            browser=getattr(pw,mode).launch()
            try:
                check(browser, mode, root, engine)
            finally:
                browser.close()
                engine.terminate()
                engine.wait()
