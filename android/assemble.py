"""Generate one self-contained Android page. Keep platform adapters out of desktop builds."""
from pathlib import Path
import base64, re, sys, html
here=Path(__file__).parent.resolve()
ui=here.parent/'ui'
mobile=here/'ui'
out=Path(sys.argv[1])
out.mkdir(exist_ok=True,parents=True)
page=(ui/'index.html').read_text()
page=page.replace('Scroll to zoom.', 'Pinch to zoom.').replace('Click ', 'Tap ')
page=page.replace(' You can also use Ctrl or Command while clicking.', '')
page=page.replace('type the stitch count beside the slider, press Enter and choose', 'expand the timeline in Preview, choose a stitch and tap')
js=(ui/'app.js').read_text()
# Fail at build time if a desktop change invalidates an Android extension point.
def sub(s,anchor,new):
    assert s.count(anchor)==1, anchor
    return s.replace(anchor,new)
fabric=(ui/'fabric.js').read_text().replace('SAMPLE_FABRIC_JPEG',base64.b64encode((ui/'sweatshirt.jpg').read_bytes()).decode())
js=sub(js,"/* insert-fabric-controller */",fabric)
page=sub(page,'<script src="app.js"></script>',(ui/'fabric.html').read_text()+'<script src="app.js"></script>')
js=sub(js, "send('ready');", (mobile/'studio.js').read_text()+"\nsend('ready');")
js=sub(js, "  send(kind,{settings});", "  if (kind==='export') return exportSheet();\n  send(kind,{settings});")
js=sub(js, 'const base = Math.max(.25, Math.min((w-138)/hw, (h-169)/hh));', 'const base = Math.max(.12, Math.min((w-89)/hw, (h-76)/hh));')
js=sub(js,'function showPanel(name) {','function showPanel(name) {\n  phonePanel(name);')
js=sub(js,'function updateStats() {','function updateStats() {\n  phoneStats();')
js=sub(js,'function updatePreviewTools() {','function updatePreviewTools() {\n  phonePreview();')
js=sub(js,"  send('dirty', {value});","  phoneDirty(value, arguments.length === 0);")
version=re.search(r'android:versionName="([\w.-]+)"',(here/'AndroidManifest.xml').read_text()).group(1)
js=sub(js,'__ANDROID_VERSION__',version)
js=sub(js,"  if (panMode) return {type:'pan'};","  if (panMode || view==='stitches') return {type:'pan'};")
book=(ui/'guide.html').read_text().split('<!-- guide-start -->')[1].split('<!-- guide-end -->')[0]
# Keep the hardware advice shared. Match the first steps and file actions to the phone.
for original,phone in [
    ('<button id="closeBook"', '<button autofocus id="closeBook"'),
    ("dialog.showModal();find.value='';search();find.focus();", "dialog.showModal();find.value='';search();"),
    ('<b>Open</b> an image or drop it onto the hoop.', 'Tap <b>Gallery</b> and pick a picture. For a logo or project choose <b>Files → Open from Files</b>.'),
    ('Choose <b>Slice</b> to refresh Preview.', 'Changes update automatically. Tap <b>Done</b> and open <b>Preview</b>.'),
    ('<b>Export JEF</b>, copy it to the USB folder below,', 'Tap <b>Export</b>, send the JEF to the drive as described in USB transfer,'),
    ('Prepare, Trace and Preview','Arrange, Trace and Preview'),
    ('Prepare shows the image.', 'Arrange shows the image. Pinch to zoom. Drag the design to move it or a corner to resize it.'),
    ('Save SVG keeps', '<b>Files → Save traced SVG</b> keeps'),
    ('Open the question mark in the toolbar and choose', 'Open <b>Files → Sample designs</b> and choose'),
    ('in Preview, type the number of completed stitches in <b>Go to stitch</b> and press Enter. You can also drag the playhead and step with the arrow keys.', 'in Preview, tap the arrow beside the timeline. Drag the playhead or enter the stitch number in <b>Go to stitch</b>.'),
    ('Computer to machine', 'Phone to machine'),
    ('There is no direct computer cable workflow.', 'Use a USB OTG adapter with a phone that supports USB storage.'),
    ('On the computer choose <b>Export JEF</b>. Use a short name such as <code>MOTH.JEF</code>. Copy the file to the existing folder shown below.',
     'Connect the stick to your phone. Tap <b>Export</b>, enter a short name such as <code>MOTH</code> and check the drive name. An SD card can also appear here.</li>'
     '<li>Tap <b>Choose USB folder</b>. Open <b>Embf5 → MyDesign</b> on the drive. Tap <b>Use this folder → Allow</b>. If the folders are missing, create and select <b>Embf5</b> on the stick. LaGnome can create <b>MyDesign</b> inside it.</li>'
     '<li>Tap <b>Send to</b> and wait for <b>Transfer verified</b>. Already linked drives remember the folder. If the drive is missing, use <b>Save JEF to Files</b> and copy the file to the folder below.'),
    ('<ol start="3"><li>Eject the stick', '<ol start="5"><li>Eject the stick in Android Files'),
    ('SVG files on the computer', 'SVG files on the phone'),
    ('Read the status at the bottom of Preview.', 'Tap the dimensions in Preview to check the design.'),
]:
    book=sub(book,original,phone)
book=book.replace('Click ', 'Tap ').replace(' click ', ' tap ')
refs=[html.unescape(t) for t in re.findall(r'<a href="([^"]+)"',book)]
assert all(u.startswith('https://www.janome.com/') for u in refs)
(out/'references.txt').write_text('\n'.join(refs))
css=(ui/'style.css').read_text()+'\n'+(mobile/'studio.css').read_text()+'\n'+(ui/'fabric.css').read_text()
page=sub(page,'<head>',"""<head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'; frame-src 'none'">""")
page=sub(page,'<link rel="stylesheet" href="style.css">','<style>'+css+'</style>')
page=sub(page,'<script src="app.js"></script>',(mobile/'phone.html').read_text()+'<script>'+(mobile/'port.js').read_text()+'</script>\n<script>'+js+'</script>\n<dialog id="manual">'+book+'</dialog>')
page=page.replace('gnome.png','data:image/png;base64,'+base64.b64encode((ui/'gnome.png').read_bytes()).decode())
(out/'studio.html').write_text(page)
