"""Generate small local decoder fixtures, compare imports, then slice to JEF.
Usage: python tests/imports.py target/release/examples/pipeline
Requires Pillow (including AVIF) and pillow-heif.
"""
from pathlib import Path
from PIL import Image, ImageDraw
import json, tempfile, subprocess, sys
import pillow_heif
pillow_heif.register_heif_opener()
pipeline=Path(sys.argv[1]).resolve()

def verify(path, expect=None):
    with tempfile.TemporaryDirectory() as out:
        p = subprocess.Popen([pipeline,path,out],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8")
        try:
            assert json.loads(p.stdout.readline())['type']=='init'
            doc=json.loads(p.stdout.readline())
            assert doc['type']=='image'
            w,h=doc['width'],doc['height']
            if expect: assert (w,h)==expect,(path,w,h)
            params=doc['settings']
            for kind in ('slice','export','save','svg'):
                req={'settings':params,'type':kind}
                if kind=='slice': req['id']=1
                print(json.dumps(req),file=p.stdin,flush=True)
                reply=json.loads(p.stdout.readline())
                if kind=='slice':
                    assert reply['type']=='plan' and not reply['invalid'] and reply['shapes'],reply.get('message',path)
                    original=reply['plan']
                else: assert reply['type']=='success'
            p.stdin.close()
            assert p.wait(timeout=10)==0
            saved=Path(out)/'design.loom'
            run=subprocess.run([pipeline,saved],input=json.dumps({'type':'slice','id':2,'settings':params})+'\n',capture_output=True,check=True,text=True,encoding='utf-8')
            msgs=list(map(json.loads,run.stdout.splitlines()))
            assert msgs[1]['settings']==params and msgs[2]['plan']==original, path
            assert (Path(out)/'design.JEF').stat().st_size>128
            assert '<path ' in (Path(out)/'design.svg').read_text()
            print('PASS',path.name,w,h,len(original['blocks']),'sections')
        finally:
            if p.poll() is None: p.terminate()

with tempfile.TemporaryDirectory() as temp:
    d=Path(temp)
    img=Image.new("RGB",(176,128),"white")
    g=ImageDraw.Draw(img)
    g.ellipse((14,14,100,100),fill='red')
    g.rectangle((119,9,161,119),fill='blue')
    for ext in ('png','jpg','tif','webp','gif','bmp','tga','ppm','avif','heic','ico','qoi','dds'):
        f=d/f'førsøg β.{ext}'
        img.save(f,format={'heic':'HEIF'}.get(ext))
        verify(f,None if ext=='ico' else img.size)
    for mode,ext in [('1','pbm'),('L','pgm'),('P','png'),('I;16','tif'),('CMYK','jpg')]:
        f=d/f'types-{mode}.{ext}'
        img.convert(mode).save(f)
        verify(f,img.size)
    exif=Image.Exif()
    exif[274]=6
    f=d/'orientation.jpg'
    img.save(f,exif=exif)
    verify(f,(128,176))
    f=d/'signal.svg'
    f.write_text('<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect x="10" y="12" width="60" height="25" fill="blue"/></svg>')
    verify(f,(2400,1200))
    for ext,data in [('png',b'no'),('svg',b'<broken>'),('loom',b'{}'),('gif',b''),('avif',b'123')]:
        f=d/f'invalid.{ext}'
        f.write_bytes(data)
        proc=subprocess.run([pipeline,f],capture_output=True,timeout=10)
        assert proc.returncode==1 and b'panicked' not in proc.stderr,(ext,proc)
print('Invalid inputs rejected cleanly.')
