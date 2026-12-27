// Optional photo preview. The editor shares only its completed needle paths and chart.
// Coordinates in the thread texture are millimetres. Photo placement stays local to this dialog.
const fabric=(()=>{
  const dialog=$('fabricTry'), canvas=$('fpCanvas'), stage=$('fpStage');
  const paint=canvas.getContext('2d',{alpha:false});
  const sample='data:image/jpeg;base64,SAMPLE_FABRIC_JPEG';
  const controls=['Size','Angle','Tilt','Light'].map(key=>$('fp'+key));
  const size=controls[0],angle=controls[1],tilt=controls[2],folds=controls[3];
  const rad=Math.PI/180;
  const pointers=new Map();
  let photo=null,texture=null,bounds=null,cx=0,cy=0,revision=0,frame=0,anchor=null;
  let before=false,pending=false,ruler=null,matched=null,cursor=null;
  const moveLabel=canvas.getAttribute('aria-label');
  const offset=()=>desktop?12:0;
  const instr=()=>desktop?'Drag to place · Scroll to resize':'Drag to place · Pinch to resize';
  function tell(text='',warning=false){
    $('fpStatus').textContent=text;
    $('fpStatus').hidden=!text;
    $('fpStatus').classList.toggle('warn',warning);
  }
  function wait(text=''){
    pending=!!text;
    $('fpWait').hidden=!pending;
    $('fpWaitText').textContent=text;
    dialog.setAttribute('aria-busy',String(pending));
    for(const node of dialog.querySelectorAll('button,input,select'))node.disabled=pending;
    $('fpSave').disabled=pending||!photo||before||!!ruler;
    $('fpOriginal').disabled=pending||!photo||!!ruler;
    if(ruler)measureHint();
  }
  function fit(){
    if(!photo||!dialog.open)return;
    const w=stage.clientWidth-2*offset(),h=stage.clientHeight-2*offset();
    const scale=Math.min(w/photo.w,h/photo.h);
    canvas.style.width=photo.w*scale+'px';
    canvas.style.height=photo.h*scale+'px';
  }
  new ResizeObserver(fit).observe(stage);
  function limits(){
    let x0=Infinity,x1=-Infinity,y0=Infinity,y1=-Infinity;
    for(const layer of sections)for(const p of layer.points){
      x0=Math.min(x0,p.x,p.px);x1=Math.max(x1,p.x,p.px);
      y0=Math.min(y0,p.y,p.py);y1=Math.max(y1,p.y,p.py);
    }
    const w=Math.max(.4,x1-x0),h=Math.max(.4,y1-y0);
    return {x:x0,y:y0,w,h};
  }
  function buffer(w,h){
    const c=document.createElement('canvas');
    c.width=w;c.height=h;
    return c.getContext('2d',{willReadFrequently:true});
  }
  // Rasterize each sewn segment as a fine rounded strand, in machine order. Lighting
  // varies across the cylinder, along its twist, and at the two penetration points.
  // Jumps are never in section.points and therefore never appear on the fabric.
  function strands(){
    const b=bounds, scale=Math.min(24,1440/Math.max(b.w,b.h));
    const pad=Math.ceil(scale*.8)+2;
    const w=Math.ceil(b.w*scale)+2*pad,h=Math.ceil(b.h*scale)+2*pad;
    const base=buffer(w,h), image=base.createImageData(w,h), px=image.data;
    const sheen={matte:.22,satin:.72,gloss:1.28}[$('fpThread').value];
    const radius=Math.max(1.05,scale*.213);
    const twist=new Float32Array(256);
    for(let i=0;i<256;i++)twist[i]=Math.sin(i*Math.PI/128);
    let seq=0;
    for(const layer of sections){
      const [r,g,blue]=chart.get(layer.id)?.rgb||[90,90,90];
      for(const p of layer.points){
        const x=(p.x-b.x)*scale+pad, y=(p.y-b.y)*scale+pad;
        const vx=(p.px-p.x)*scale,vy=(p.py-p.y)*scale;
        const length=Math.hypot(vx,vy);
        if(length<.01)continue;
        const ux=vx/length,uy=vy/length, light=.77*uy-.63*ux;
        const sx=Math.max(0,Math.floor(Math.min(x,x+vx)-radius-1));
        const sy=Math.max(0,Math.floor(Math.min(y,y+vy)-radius-1));
        const ex=Math.min(w,Math.ceil(Math.max(x,x+vx)+radius+1));
        const ey=Math.min(h,Math.ceil(Math.max(y,y+vy)+radius+1));
        const seed=(seq++*127)&255;
        const shine=sheen*(.42+.58*light*light);
        for(let j=sy;j<ey;j++)for(let i=sx;i<ex;i++){
          const dx=i+.5-x,dy=j+.5-y;
          const along=dx*ux+dy*uy,side=dy*ux-dx*uy,end=Math.min(along,length-along);
          const d=end<0?Math.sqrt(side*side+end*end):Math.abs(side);
          const alpha=Math.min(1,radius+.5-d);
          if(alpha<=0)continue;
          const u=side/radius, dent=Math.max(0,1-Math.max(0,end)/(radius*1.4));
          const twistLight=twist[((along*310/scale+u*58+seed)|0)&255];
          const shade=(.995-.255*u*u+.135*light*u+.043*twistLight)*(1-.24*dent*dent);
          const highlight=Math.max(0,1-2.7*(u-light*.34)**2);
          const shineHere=shine*(7+49*highlight*highlight)*(1-.6*dent)*(1+.22*twistLight);
          const k=(j*w+i)*4, under=px[k+3]*(1-alpha)/255,opacity=alpha+under;
          const blend=alpha/opacity;
          px[k]=px[k]*(1-blend)+(shade*r+shineHere)*blend;
          px[k+1]=px[k+1]*(1-blend)+(shade*g+shineHere)*blend;
          px[k+2]=px[k+2]*(1-blend)+(shade*blue+shineHere)*blend;
          px[k+3]=opacity*255;
        }
      }
    }
    base.putImageData(image,0,0);
    // Mip levels keep fine open patterns stable when shown at shirt-pocket sizes.
    const levels=[];
    for(let step=1; ;step*=2){
      const width=Math.ceil(w/step),height=Math.ceil(h/step);
      let pixels=px;
      if(step>1){
        const ctx=buffer(width,height);
        ctx.imageSmoothingQuality='high';
        ctx.drawImage(base.canvas,0,0,w/step,h/step);
        pixels=ctx.getImageData(0,0,width,height).data;
      }
      levels.push({w:width,h:height,pixels,scale:scale/step,ox:w/(2*step),oy:h/(2*step)});
      if(Math.min(width,height)<8||levels.length===6)break;
    }
    for(const {pixels} of levels){
      for(let i=0;i<pixels.length;i+=4){
        const a=pixels[i+3]/255;
        pixels[i]*=a;pixels[i+1]*=a;pixels[i+2]*=a;
      }
    }
    return levels;
  }

  // A low-frequency luminance field preserves folds without mapping printed
  // detail or the garment's color onto thread. No photo is stored in the design.
  function readPhoto(img,isSample){
    const w=img.naturalWidth,h=img.naturalHeight;
    if(Math.max(w,h)>1920||Math.min(w,h)<64)throw new Error('Choose a larger photo of the fabric.');
    const base=buffer(w,h);
    base.fillStyle='#fff';base.fillRect(0,0,w,h);base.drawImage(img,0,0,w,h);
    const raw=base.getImageData(0,0,w,h);
    const soft=buffer(Math.max(4,Math.ceil(w/12)),Math.max(4,Math.ceil(h/12)));
    soft.imageSmoothingQuality='high';
    soft.drawImage(base.canvas,0,0,soft.canvas.width,soft.canvas.height);
    base.drawImage(soft.canvas,0,0,w,h);
    const pixels=base.getImageData(0,0,w,h).data, light=new Uint8Array(w*h);
    for(let i=0,k=0;i<light.length;i++,k+=4)light[i]=.25*pixels[k]+.63*pixels[k+1]+.12*pixels[k+2];
    return {w,h,raw,light,isSample,output:base.createImageData(w,h)};
  }
  function geometry(ppm){
    const co=Math.cos(+angle.value*rad),si=Math.sin(+angle.value*rad),theta=+tilt.value*rad;
    const depth=Math.sin(theta)/Math.max(bounds.w,bounds.h)/2.8, squash=Math.cos(theta);
    let left=Infinity,top=Infinity,right=-Infinity,bottom=-Infinity;
    for(const x of [-bounds.w/2-.24,bounds.w/2+.24])for(const y of [-bounds.h/2-.24,bounds.h/2+.24]){
      const project=ppm/(1+depth*y);
      const u=(x*co-y*squash*si)*project,v=(x*si+y*squash*co)*project;
      left=Math.min(left,u);right=Math.max(right,u);top=Math.min(top,v);bottom=Math.max(bottom,v);
    }
    return {left,right,top,bottom,co,si,squash,depth};
  }
  function unit(){
    return Math.min(photo.w/bounds.w,photo.h/bounds.h)/100;
  }
  function maxScale(){
    const t=geometry(1);
    return Math.min((photo.w-8)/(t.right-t.left),(photo.h-8)/(t.bottom-t.top));
  }
  function placement(){
    const limit=maxScale();
    size.max=String(Math.max(1,Math.floor(limit/unit()*2)/2));
    size.min=String(Math.min(5,+size.max));
    const ppm=Math.min(limit,matched||unit()*+size.value);
    const g=geometry(ppm);
    cx=clamp(cx,4-g.left,photo.w-4-g.right);
    cy=clamp(cy,4-g.top,photo.h-4-g.bottom);
    const useMatch=matched&&matched<=limit;
    $('fpScaleLabel').textContent=useMatch?'Reference set':'Visual estimate';
    $('fpScaleLabel').classList.toggle('matched',!!useMatch);
    $('fpSizeValue').textContent=useMatch?'Matched':mm(ppm/unit())+'%';
    size.setAttribute('aria-valuetext',useMatch?'Matched to reference':mm(ppm/unit())+' percent of image fit');
    $('fpAngleValue').textContent=angle.value+'°';
    $('fpTiltValue').textContent=tilt.value+'°';
    $('fpLightValue').textContent=folds.value+'%';
    if(matched&&!useMatch)tell('Reduced to fit the photo. Reset the angle or use a wider photo to match the reference.',true);
    return {...g,ppm};
  }
  function sampleChannel(data,k,row,c,a,b,d,e){
    return data[k+c]*a+data[k+c+4]*b+data[k+c+row]*d+data[k+c+row+4]*e;
  }
  function render(){
    frame=0;
    if(!dialog.open||!photo||!texture)return;
    const {w,h,raw,light,output}=photo;
    const {left,right,top,bottom,co,si,squash,depth,ppm}=placement();
    if(before||ruler){
      paint.putImageData(raw,0,0);
      if(ruler)drawMarks();
      return;
    }
    const l=Math.max(0,Math.floor(cx+left)-8),r=Math.min(w,Math.ceil(cx+right)+8);
    const t=Math.max(0,Math.floor(cy+top)-8),b=Math.min(h,Math.ceil(cy+bottom)+8);
    const pixels=output.data;
    pixels.set(raw.data);
    const influence=+folds.value/100;
    let mean=0,n=0;
    for(let y=t;y<b;y+=8)for(let x=l;x<r;x+=8){mean+=light[y*w+x];n++;}
    mean=mean/Math.max(1,n);
    let level=texture[0];
    for(const m of texture)if(m.scale>=ppm*.97)level=m;
    const {w:tw,h:th,scale,pixels:ink,ox,oy}=level;
    const stride=tw*4, spread=Math.max(2,Math.round(Math.max(w,h)*.006));
    const shadeX=Math.round(scale*(.10*co+.19*si));
    const shadeY=Math.round(scale*(.19*co-.10*si));
    const shadowShift=4*(shadeX+tw*shadeY);
    const s=1/ppm;
    for(let y=t;y<b;y++)for(let x=l;x<r;x++){
      const i=y*w+x,k=i*4;
      const brightness=light[i], maxB=brightness+72;
      let dx=x+.5-cx,dy=y+.5-cy;
      if(influence&&x>=spread&&x<w-spread&&y>=spread&&y<h-spread){
        const curvature=influence*Math.min(9,Math.max(w,h)*.0055)/maxB;
        dx+=clamp((light[i+spread]-light[i-spread])*curvature,-3.5,3.5);
        dy+=clamp((light[i+w*spread]-light[i-w*spread])*curvature,-3.5,3.5);
      }
      const qx=(dx*co+dy*si)*s,qy=(dy*co-dx*si)*s;
      const zoom=1/(squash-qy*depth);
      if(zoom<=0)continue;
      const u=ox+qx*squash*zoom*scale-.5, v=oy+qy*zoom*scale-.5;
      if(u<0||u>=tw-1||v<0||v>=th-1)continue;
      const ix=u|0,iy=v|0,base=4*(iy*tw+ix);
      const fu=u-ix,fv=v-iy;
      const a=(1-fu)*(1-fv),c=fu*(1-fv),d=(1-fu)*fv,e=fu*fv;
      const alpha=sampleChannel(ink,base,stride,3,a,c,d,e)/255;
      const sk=base-shadowShift;
      const shadow=sk>=0&&sk+stride+7<ink.length?sampleChannel(ink,sk,stride,3,a,c,d,e)/255:0;
      if(alpha<=0&&shadow<=0)continue;
      const behind=(1-alpha)*(1-.32*shadow);
      const diffuse=1+influence*clamp((brightness-mean)/(mean+54)*1.32,-.59,.34);
      for(let j=0;j<3;j++){
        pixels[k+j]=raw.data[k+j]*behind+sampleChannel(ink,base,stride,j,a,c,d,e)*diffuse;
      }
    }
    paint.putImageData(output,0,0);
  }
  function refresh(){
    if(!frame)frame=requestAnimationFrame(render);
  }

  function drawMarks(){
    const resolution=canvas.width/Math.max(1,canvas.clientWidth);
    paint.save();
    const [a,b]=ruler;
    if(b){
      paint.lineCap='round';
      paint.beginPath();paint.moveTo(a.x,a.y);paint.lineTo(b.x,b.y);
      paint.strokeStyle='#003e39';paint.lineWidth=5*resolution;paint.stroke();
      paint.strokeStyle='#fff';paint.lineWidth=2*resolution;paint.stroke();
    }
    for(const p of ruler){
      paint.beginPath();paint.arc(p.x,p.y,6*resolution,0,Math.PI*2);
      paint.fillStyle='#007569';paint.fill();
      paint.lineWidth=2*resolution;paint.strokeStyle='#fff';paint.stroke();
    }
    if(cursor){
      const {x,y}=cursor,d=12*resolution;
      paint.beginPath();
      paint.moveTo(x-d,y);paint.lineTo(x+d,y);
      paint.moveTo(x,y-d);paint.lineTo(x,y+d);
      paint.strokeStyle='#163332';paint.lineWidth=4*resolution;paint.stroke();
      paint.strokeStyle='#fff';paint.lineWidth=1.6*resolution;paint.stroke();
    }
    paint.restore();
  }
  function reference(){
    if(!ruler||ruler.length!==2)return 0;
    const [a,b]=ruler, length=readNumber($('fpKnown'));
    if(!Number.isFinite(length)||length<=0||length>10000)return 0;
    const distance=Math.hypot(a.x-b.x,a.y-b.y);
    return distance<8?0:distance/length;
  }
  function measureHint(){
    if(!ruler)return;
    const ppm=reference();
    $('fpApply').disabled=pending||!ppm||ppm>maxScale();
    const hint=!ruler.length?'Mark the first end of an object with a known length, such as a ruler on the fabric.':
      ruler.length===1?'Mark its other end on the photo.':
      !ppm?'Choose two different points and enter a length in mm.':
      ppm>maxScale()?'That scale is too large for this photo. Check the length or use a wider photo.':
      'Enter the distance you marked. Tap the photo to start again.';
    $('fpMeasureHint').textContent=hint+(desktop&&ruler.length<2?' Click on the photo or use the arrow keys and Enter.':'');
    $('fpInstruction').textContent=!ruler.length?'Mark the first point':ruler.length===1?'Mark the second point':'Reference marked';
  }
  function calibrate(on){
    pointers.clear();anchor=null;
    ruler=on?[]:null;before=false;
    dialog.classList.toggle('measuring',on);
    canvas.setAttribute('aria-label',on?'Use arrow keys to position the crosshair. Press Enter to mark each end. Escape cancels.':moveLabel);
    cursor=(on&&desktop)?{x:photo.w/2,y:photo.h/2}:null;
    active($('fpOriginal'),false);
    $('fpCalibration').hidden=!on;
    $('fpMeasure').hidden=on;
    canvas.classList.toggle('measure',on);
    $('fpInstruction').textContent=instr();
    wait();
    if(on){
      tell();measureHint();
      $('fpCalibration').scrollIntoView({block:'nearest'});
      canvas.focus({preventScroll:true});
    }
    refresh();
  }
  $('fpKnown').oninput=measureHint;
  $('fpMeasure').onclick=()=>calibrate(true);
  $('fpCancel').onclick=()=>calibrate(false);
  $('fpApply').onclick=()=>{
    const ppm=reference();
    if(!ppm||ppm>maxScale())return;
    matched=ppm;
    size.value=String(ppm/unit());
    calibrate(false);
    tell('Matched to your reference. Curves and camera perspective can affect scale.');
  };
  function showStitches(){
    if(before){before=false;active($('fpOriginal'),false);$('fpSave').disabled=false;$('fpInstruction').textContent=instr();}
    if(ruler)calibrate(false);
    tell();refresh();
  }
  function reset(){
    if(!photo)return;
    cx=photo.w*(photo.isSample ? .565 : .5);
    cy=photo.h*(photo.isSample ? .56 : .5);
    matched=null;angle.value=tilt.value='0';size.max='96';size.value='48';folds.value='65';
    calibrate(false);
    tell();
  }
  $('fpOriginal').onclick=()=>{
    before=!before;
    active($('fpOriginal'),before);
    $('fpSave').disabled=before;
    $('fpInstruction').textContent=before?'Original photo':instr();
    tell();refresh();
  };
  $('fpReset').onclick=reset;
  for(const slider of controls)slider.oninput=()=>{
    if(slider===size)matched=null;
    showStitches();$('fpInstruction').textContent=instr();
  };
  $('fpThread').onchange=()=>{
    wait('Lighting the thread…');
    const ticket=revision;
    requestAnimationFrame(()=>requestAnimationFrame(()=>{
      if(ticket!==revision||!dialog.open)return;
      try{texture=strands();wait();showStitches();}catch{wait();tell('Couldn’t render the thread. Try a simpler design.',true);}
    }));
  };

  function point(event){
    const rect=canvas.getBoundingClientRect();
    return {x:(event.clientX-rect.left)*canvas.width/rect.width,y:(event.clientY-rect.top)*canvas.height/rect.height};
  }
  function pair(){
    const [a,b]=[...pointers.values()];
    return !b?a:{x:(a.x+b.x)/2,y:(a.y+b.y)/2,
      distance:Math.max(2,Math.hypot(a.x-b.x,a.y-b.y)),angle:Math.atan2(b.y-a.y,b.x-a.x)/rad};
  }
  function begin(){
    anchor=pointers.size?{...pair(),cx,cy,size:+size.value,rotation:+angle.value}:null;
  }
  canvas.onpointerdown=ev=>{
    if(!photo||pending||before||ev.button!==0||pointers.size>=2)return;
    ev.preventDefault();canvas.focus({preventScroll:true});
    if(ruler){
      if(ruler.length===2)ruler=[];
      cursor=null;ruler.push(point(ev));measureHint();refresh();return;
    }
    tell();
    canvas.setPointerCapture(ev.pointerId);
    pointers.set(ev.pointerId,point(ev));begin();
  };
  canvas.onpointermove=ev=>{
    if(!anchor||!pointers.has(ev.pointerId))return;
    pointers.set(ev.pointerId,point(ev));
    const p=pair();
    cx=anchor.cx+p.x-anchor.x;cy=anchor.cy+p.y-anchor.y;
    if(p.distance&&anchor.distance){
      matched=null;
      size.value=String(anchor.size*p.distance/anchor.distance);
      angle.value=String(((anchor.rotation+p.angle-anchor.angle+900)%360)-180);
    }
    refresh();
  };
  function end(ev){
    if(pointers.delete(ev.pointerId))begin();
  }
  canvas.onpointerup=canvas.onpointercancel=canvas.onlostpointercapture=end;
  function adjustSize(delta){
    matched=null;
    size.value=String(+size.value+delta);
    showStitches();
  }
  canvas.addEventListener('wheel',ev=>{
    if(!photo||pending||before||ruler)return;
    ev.preventDefault();adjustSize(ev.deltaY<0?2:-2);
  },{passive:false});
  canvas.onkeydown=ev=>{
    if(!photo||pending||before)return;
    const step=(ev.shiftKey?10:1)*canvas.width/Math.max(canvas.clientWidth,1);
    if(ruler){
      const p=cursor||ruler[ruler.length-1]||{x:canvas.width/2,y:canvas.height/2};
      const next={...p};
      switch(ev.key){
        case 'ArrowLeft':next.x-=step;break;
        case 'ArrowRight':next.x+=step;break;
        case 'ArrowUp':next.y-=step;break;
        case 'ArrowDown':next.y+=step;break;
        case 'Enter':case ' ':
          ev.preventDefault();
          if(ev.repeat)return;
          if(ruler.length===2)ruler=[];
          ruler.push(next);cursor=null;measureHint();refresh();
          if(ruler.length===2){$('fpKnown').focus();$('fpKnown').select();}
          return;
        default:return;
      }
      ev.preventDefault();
      cursor={x:clamp(next.x,0,canvas.width-1),y:clamp(next.y,0,canvas.height-1)};
      refresh();return;
    }
    switch(ev.key){
      case 'ArrowLeft':cx-=step;break;
      case 'ArrowRight':cx+=step;break;
      case 'ArrowUp':cy-=step;break;
      case 'ArrowDown':cy+=step;break;
      case '+':case '=':adjustSize(1);break;
      case '-':adjustSize(-1);break;
      default:return;
    }
    ev.preventDefault();refresh();
  };

  function loadPhoto(url,isSample=false){
    const ticket=++revision;
    const failure=()=>{
      if(ticket!==revision||!dialog.open)return;
      wait();tell('Couldn’t load that image. Choose a clear photo at least 64 pixels across.',true);
    };
    if(typeof url!=='string'||!/^data:image\/(jpeg|png|webp);base64,/.test(url))return failure();
    wait('Preparing stitches…');
    const img=new Image();
    img.onerror=failure;
    img.onload=()=>{
      if(ticket!==revision||!dialog.open)return;
      try{
        const next=readPhoto(img,isSample);
        if(!texture)texture=strands();
        photo=next;
        canvas.width=photo.w;canvas.height=photo.h;
        $('fpKind').textContent=isSample?'Sample sweatshirt':'Your photo';
        $('fpSample').hidden=isSample;
        fit();reset();
        $('fpPrivacy').textContent=isSample?'For best results, take a straight-on photo in soft light.':'This photo stays on your device. Closing this preview clears the photo from the editor.';
        dialog.querySelector('.fpScroll').scrollTop=0;
      }catch{failure();}
    };
    img.src=url;
  }
  function receive(m){
    if(!dialog.open)return;
    if(m.loading){wait('Opening photo…');return;}
    if(m.url){loadPhoto(m.url);return;}
    wait();
    if(m.error)tell(m.error,true);
    else tell(m.message||'');
  }
  function choose(source){
    if(pending)return;
    tell();wait('Choosing a fabric photo…');
    send('fabric',{source});
  }
  $('fpPick').onclick=()=>choose('photo');
  $('fpSample').onclick=()=>loadPhoto(sample,true);
  $('fpCamera').hidden=desktop;
  $('fpCamera').onclick=()=>choose('camera');
  $('fpSave').onclick=()=>{
    if(!photo||pending||before||ruler)return;
    if(frame){cancelAnimationFrame(frame);frame=0;}
    render();tell();wait('Preparing PNG…');
    const ticket=revision;
    canvas.toBlob(blob=>{
      if(!dialog.open||ticket!==revision)return;
      const fail=()=>{wait();tell('Couldn’t save this mockup. Try a smaller photo.',true);};
      if(!blob||blob.size>20*1024*1024)return fail();
      const reader=new FileReader();
      reader.onload=()=>{if(dialog.open&&ticket===revision)send('fabric',{source:'save',png:reader.result.split(',')[1]});};
      reader.onerror=fail;
      reader.readAsDataURL(blob);
    },'image/png');
  };
  function open(){
    if(!total||slicing||busy()||dialog.open)return;
    pause();bounds=limits();
    $('fpMeta').textContent=dimensions([bounds.w,bounds.h])+' · '+fmt(total)+' stitches';
    $('fpThread').value='satin';
    $('fpKind').textContent='Sample sweatshirt';
    $('fpInstruction').textContent=instr();
    $('fpPrivacy').textContent='For best results, take a straight-on photo in soft light.';
    $('fpKnown').value='100';tell();
    dialog.showModal();
    if(desktop)send('fabric',{source:'enter'});
    loadPhoto(sample,true);
  }
  function back(){
    if(!dialog.open||pending)return;
    if(ruler){calibrate(false);return;}
    releasePhoto();
    dialog.close();
  }
  $('fpClose').onclick=back;
  dialog.oncancel=ev=>{ev.preventDefault();back();};
  dialog.onclose=()=>{if(!dialog.open&&photo)releasePhoto();};
  function releasePhoto(){
    revision++;
    if(frame)cancelAnimationFrame(frame);
    frame=0;photo=null;texture=null;bounds=null;anchor=null;before=false;ruler=null;cursor=null;
    pointers.clear();canvas.width=canvas.height=1;
    if(desktop)send('fabric',{source:'leave'});
  }
  return {open,back,receive};
})();
