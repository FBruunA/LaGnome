// Phone-only extension inside the editor's closure. All edits, undo, validation,
// thread counts, pinned stops and exports still use the desktop document model.
Object.assign(svg,{
  usb:'<path d="M12 17V4m-2 2 2-3 2 3M5 10v2c0 3 7 2 7 6m7-8v1c0 3-7 2-7 6"/><circle cx="12" cy="19" r="2"/><circle cx="5" cy="9" r="1.5"/><rect x="17.5" y="6.5" width="3" height="3" rx=".4"/>',
  gallery:'<rect x="5" y="3" width="16" height="16" rx="3"/><path d="m5 15 4-4 3 3 4-5 5 6M2 7v11q0 4 4 4h11"/><circle cx="10" cy="8" r="1.1"/>',
  phone:'<rect x="6" y="2" width="12" height="20" rx="2.5"/><path d="M11 18h2"/>',
  more:'<path stroke-width="3.6" d="M5 12h.1M12 12h.1M19 12h.1"/>',
  hoop:'<rect x="5" y="4" width="16" height="16" rx="4"/><path d="M2 10h3v4H2zm11-8v4m0 12v4M3 12h4m12 0h4"/>',
  send:'<path d="M12 16V3m-5 5 5-5 5 5M4 13v6q0 2 2 2h12q2 0 2-2v-6"/>',
  tools:'<path d="M3 6h4m5 0h9M3 18h9m5 0h4M3 12h11m5 0h2"/><circle cx="9.5" cy="6" r="2.5"/><circle cx="16.5" cy="12" r="2.5"/><circle cx="14.5" cy="18" r="2.5"/>'
});
const q = selector=>document.querySelector(selector);
const compose = (id,name,label='')=>$(id).innerHTML=icon(name)+(label?'<span>'+label+'</span>':'');
const body=document.body, workspace=q('.workspace'), inspector=q('main > aside'), dock=$('dock');
const panelBtns=all('.tabs button'), setupButton=panelBtns[0], zoneButton=panelBtns[1], threadButton=panelBtns[2];
let sheet='', loadingPhone=false, devices=[], hasUsb=false, focusDrive='', initialDrive=null;
const mascot=$('mascot');
q('.brand').innerHTML='<div class="wordmark">LaGnome</div>';
q('.brand').prepend(mascot);
q('.wordmark').append(q('.document'));
$('modeBar').prepend($('viewmode'));
$('modeBar').insertBefore($('home'),$('options'));
workspace.prepend($('modeBar'));
$('measureBar').append(q('.zoom'));
$('viewport').after($('measureBar'));
$('measureBar').after($('phoneInfo'));
$('phoneTrack').prepend($('previous'),$('play'),$('next'),$('scrubber'));
q('.player').prepend($('phoneTrack'));
q('.player').append($('status').closest('.stats'));
inspector.prepend($('sheetTitle'));
$('files').before(...panelBtns);
for(const [id,name,label] of [['gallery','gallery','Gallery'],['files','folder','Files'],['options','tools'],['closeSheet','down'],['dismissExport','close'],['playerTools','down'],['phoneSave','phone','Save JEF to Files'],['export','send','Export']]) compose(id,name,label);
$('export').setAttribute('aria-label','Export JEF to USB or Files');
for(const [id,label] of Object.entries({undo:'Undo',redo:'Redo',home:'Fit hoop',previous:'Previous color',next:'Next color',play:'Play or pause',zoomIn:'Zoom in',zoomOut:'Zoom out',close:'Close',rotate:'Rotate',center:'Center design',mirror:'Mirror'})) $(id).setAttribute('aria-label',label);
threadButton.querySelector('.icon').innerHTML=svg.spool;
q('.viewmode [data-view=artwork]').innerHTML=icon('image')+'Arrange';
$('sheetTitle').after($('traceTools'));
$('zoneList').querySelector('.listHint').textContent='Tap an area to select it or use Skip to leave it out.';
$('zoneInputs').prepend($('patternTiles'));
$('zoneSelection').querySelector('.heading').after($('zoneMeasures'));
$('zoneReset').textContent='Reset';
const pickAgain=document.createElement('button');
pickAgain.id='pickAgain';pickAgain.className='text';pickAgain.innerHTML=icon('trace')+'Colors';
pickAgain.setAttribute('aria-label','Choose other colors or areas');
q('.selectionActions').prepend(pickAgain);
$('zoneSelection').prepend(q('.selectionActions'));
$('zoneList').before($('chooseZone').parentElement);
pickAgain.onclick=()=>{$('zonePanel').scrollTop=0;setView('trace');};
function phonePanel(name) {
  if(loadingPhone)return;
  sheet=name;body.dataset.sheet=name;
  $('sheetName').textContent=({zonePanel:'Zones',setup:'Setup',sequence:'Threads'})[name];
  $('sheetTitle').classList.remove('dragging');
  body.classList.remove('expanded');
  $(name).scrollTop=0;
  pause();collapsePlayer();scheduleDraw();
}
function collapseSheet() {
  if(!sheet)return;
  loadingPhone=true;showPanel('setup');loadingPhone=false;
  sheet='';body.dataset.sheet='';body.classList.remove('expanded');
  panelBtns.forEach(btn=>active(btn,false));
  if(view==='trace')setView('stitches');
  scheduleDraw();
}
function showPicked(){
  updateMulti();
  if(!chosen.size||$('multiPick').checked)return;
  requestAnimationFrame(()=>{
    if(!sheet||$('zoneSelection').hidden)return;
    $('zonePanel').scrollTop+=$('zoneSelection').getBoundingClientRect().top-$('zonePanel').getBoundingClientRect().top;
  });
}
$('doneSheet').onclick=$('doneZones').onclick=$('closeSheet').onclick=collapseSheet;
for(const btn of panelBtns) btn.addEventListener('click',ev=>{
  if(sheet===btn.dataset.panel) {ev.stopImmediatePropagation();collapseSheet();}
  else if(btn.dataset.panel!=='zonePanel' && view==='trace')setView('stitches');
},true);
function updateMulti(){
  const multi=$('multiPick').checked;
  $('chooseZone').textContent=multi&&chosen.size?'Edit '+fmt(chosen.size)+(chosen.size===1?' area':' areas'):'Trace';
}
$('multiPick').addEventListener('change',updateMulti);
$('chooseZone').onclick=()=>{
  setView('trace'); if(chosen.size)$('zonePanel').scrollTop+=$('zoneSelection').getBoundingClientRect().top-$('zonePanel').getBoundingClientRect().top;
};
$('patternTiles').addEventListener('click',ev=>{ if(ev.target.closest('[data-motif-choice]')) setView('stitches'); });
$('zonePattern').addEventListener('change',()=>setView('stitches'));
$('sheetTitle').addEventListener('pointerdown',ev=>{
  if(ev.target.closest('button'))return;
  const start=ev.clientY;
  $('sheetTitle').setPointerCapture(ev.pointerId);
  $('sheetTitle').onpointerup=up=>{
    let dy=up.clientY-start;
    if(dy>36 && !body.classList.contains('expanded'))collapseSheet();
    else body.classList.toggle('expanded',dy < -25 || (Math.abs(dy)<8&&!body.classList.contains('expanded')));
  };
});
$('measure').onclick=()=>$('status').click();
$('spec').onclick=()=>setupButton.click();
function phoneStats(){
  if(!settings)return;
  const extent=slicing?null:extents(traced);
  $('measure').innerHTML=icon('ruler')+'<span>'+e(extent?extent.size:dimensions(size(settings)))+(extent?'':' artwork')+'</span>';
  const profile=$('profile').selectedOptions[0]?.textContent || 'Auto';
  $('spec').innerHTML=icon('hoop')+'<span>Hoop '+settings.hoop+'</span><i></i><span>'+e(profile)+'</span>'+icon('down');
}
function collapsePlayer(){body.classList.remove('playback');$('playerTools').setAttribute('aria-expanded','false');}
$('playerTools').onclick=()=>{
  const open=body.classList.toggle('playback');
  $('playerTools').setAttribute('aria-expanded',String(open));
};
$('gallery').onclick=()=>{pause();send('gallery');};
$('files').onclick=fileMenu;
q('.brand').onclick=fileMenu;
function item(id,art,title,hint=''){
  return '<button class="phoneItem" id="'+id+'">'+icon(art)+'<span>'+title+(hint?'<small>'+hint+'</small>':'')+'</span>'+icon('right')+'</button>';
}
function bind(id,action){ $(id).onclick=()=>{$('dialog').close();action();}; }
function fileMenu(){
  pause();
  modal('Files & help',
    item('pickPhoto','gallery','Choose from gallery','Share only the photo you pick')+
    item('browse','folder','Open from Files','Artwork, SVG or a .loom project')+
    item('keepProject','save','Save project','Keep an editable .loom copy')+
    item('keepArt','trace','Save traced SVG')+
    '<h3>Learn & explore</h3>'+
    item('samples','image','Sample designs')+item('useHelp','help','Using LaGnome on Android')+
    item('fieldGuide','machine','Janome 350E guide')+
    '<p class="phoneFoot">LaGnome · Android preview 0.4.0 · Offline</p>');
  bind('pickPhoto',()=>$('gallery').click());bind('browse',()=>$('open').click());
  bind('keepProject',()=>fileAction('save'));bind('keepArt',()=>fileAction('svg'));
  bind('samples',sampleMenu);bind('useHelp',helpPhone);bind('fieldGuide',()=>$('guide').click());
}
function sampleMenu(){
  modal('Sample designs',item('blueDemo','spool','Blue Garden','Try a different fill on all eight blue petals')+
    item('mothDemo','image','Luna moth','Explore automatic color changes')+
    item('patternDemo','layers','Pattern sampler','Compare eight fill patterns')+item('logoDemo','needle','LaGnome','Try the mascot'));
  for(const [id,cmd] of Object.entries({blueDemo:'garden',mothDemo:'demo',patternDemo:'sampler',logoDemo:'mascot'}))bind(id,()=>send(cmd));
}
function helpPhone(){
  modal('Your first design',
    '<h3>Start with a picture</h3><p>Tap Gallery and choose a photo, or Files for a logo or project. Android shares just the file you choose. Clean shapes work best. Unsaved edits are kept privately for recovery when the app goes to the background.</p>'+
    '<h3>Check the hoop</h3><p>Pick your hoop and fabric profile in Setup. Pinch to zoom. In Arrange, drag your picture to move it or pull a corner to resize. In Preview, dragging moves the view only.</p>'+
    '<h3>Try the blue petals</h3><p>Open Blue Garden. Tap Zones → Blue → Zigzag. Eight petals change at once. Undo restores Wave. For more than one color, enable Select multiple and tap your swatches. Swipe up at the panel title for more space.</p>'+
    '<h3>Review the thread order</h3><p>Changes slice automatically. Use Threads for spools and pauses. Expand the timeline with its arrow, choose a stitch and tap Pause here. Extra same-thread stops need testing on scrap.</p>'+
    '<h3>Save and transfer</h3><p>Files → Save project keeps a .loom copy. Export writes the machine file. Connect a 2 GB or smaller USB stick, select its Embf5/MyDesign folder and confirm the transfer. Wait for verification and eject in Android Files.</p>'+
    '<h3>Check on the 350E</h3><p>Confirm the hoop and use Trace on the machine. Test with stabilized scrap before sewing on your final fabric.</p>'+item('fullBook','machine','Open 350E guide'));
  bind('fullBook',()=>$('guide').click());
}
$('help').onclick=helpPhone;
$('options').onclick=()=>{
  modal('View tools',item('toggleGrid','grid',grid?'Hide grid':'Show grid')+
    item('toggleJump','jump',jumps?'Hide jump stitches':'Show jump stitches')+
    item('fitView','fit','Fit hoop')+item('redoPlan','layers','Slice again','Changes are sliced automatically')+
    item('checkPlan','good','Design checks',e($('dimensions').textContent))+
    item('helpView','help','Phone controls'));
  bind('toggleGrid',()=>$('grid').click());bind('toggleJump',()=>{setView('stitches');$('jumps').click();});
  bind('fitView',resetZoom);bind('redoPlan',()=>$('slice').click());
  bind('checkPlan',()=>$('status').click());bind('helpView',helpPhone);
};
q('[data-view=trace]').addEventListener('click',()=>{if(sheet!=='zonePanel') $('zones').click();});
$('skipAreas').addEventListener('click',()=>toast('Tap a shape to skip or restore it.'));
$('includeAll').textContent='Restore all';
$('usb').onclick=()=>{if(!settings)return;fileAction('export');};
function redrawDrives(){
  const linked=devices.some(d=>d.linked&&d.writable);
  $('usb').innerHTML=icon('usb')+'<span>'+(devices.length?(linked?'Drive linked':'Drive found'):hasUsb?'USB detected':'USB')+'</span>';
  $('usb').classList.toggle('connected',!!devices.length);
  $('export').classList.toggle('hasDrive',linked);
  if(!$('transfer').open)return;
  const selected=devices.find(d=>d.id===focusDrive);
  $('driveList').innerHTML=devices.map((d,i)=>{
    const info=[d.id,d.bytes>0?(d.bytes/1e9).toFixed(1)+' GB':'',d.writable?(d.linked?'Linked':'Choose folder'):'Read-only'].filter(Boolean).join(' · ');
    return '<button class="driveRow" data-drive="'+i+'" aria-pressed="'+(d===selected)+'" '+(d.writable?'':'disabled')+'>'+icon('usb')+'<span>'+e(d.label)+'<small>'+e(info)+'</small></span>'+icon(d===selected?'check':'right')+'</button>';
  }).join('') || '<div class="noDrive">'+icon('usb')+'<span><b>'+(hasUsb?'Waiting for storage':'Connect a USB stick')+'</b><small>'+(hasUsb?'Check the drive in Android Files.':'Use a USB adapter and a stick up to 2 GB.')+'</small></span></div>';
  for(const button of all('[data-drive]'))button.onclick=()=>{
    focusDrive=devices[Number(button.dataset.drive)].id;$('usbError').hidden=true;redrawDrives();
  };
  let tips='';
  if(selected && selected.writable){
    tips='<p>Check the drive name. Android can also list SD cards.</p>';
    if(selected.bytes>2147483648)tips+='<p class="caution">Above the 350E’s 2 GB limit. Choose a smaller drive for the machine.</p>';
    if(!selected.linked){
      tips+='<p>Open <b>Embf5 → MyDesign</b> on the drive. If missing, create <b>Embf5</b> and open it. Tap <b>Use this folder → Allow</b>.</p><button class="primary transferAction" id="linkDrive">'+icon('folder')+'Choose USB folder</button>';
    }else{
      tips+='<p>Destination <b>Embf5 / MyDesign</b>. Missing folders will be created. Duplicate names get a number.</p>'+
        '<button class="primary transferAction" id="writeDrive">'+icon('usb')+'Send to '+e(selected.label)+'</button>'+
        '<div class="relink"><button class="text" id="linkDrive">Change folder</button><button class="text" id="forgetDrive">Forget access</button></div>';
    }
  } else if(devices.length)tips='<p>Select a writable drive. USB sticks and SD cards can both appear here.</p>';
  $('usbAdvice').innerHTML=tips;
  if($('linkDrive'))$('linkDrive').onclick=()=>send('link',{drive:focusDrive});
  if($('forgetDrive'))$('forgetDrive').onclick=()=>send('forget',{drive:focusDrive});
  if($('writeDrive'))$('writeDrive').onclick=()=>transfer(focusDrive);
}
function exportSheet(){
  if(!settings||slicing||busy()||drag||invalid||!total)return;
  pause();
  const stem=(source.demo?source.project||source.name:$('filename').textContent).replace(/\.[^.]*$/,'').replace(/[^a-z0-9]/gi,'').toUpperCase().slice(0,8);
  $('jefName').value=validName(stem)?stem:'DESIGN';
  $('nameError').hidden=$('usbError').hidden=$('driveSteps').hidden=true;
  const colors=[...new Set(sections.map(s=>s.id))];
  $('exportSummary').innerHTML='<div><b>Hoop '+settings.hoop+' · '+e($('measure').innerText.trim())+'</b><small>'+fmt(total)+' stitches · '+colors.length+' '+(colors.length===1?'spool':'spools')+' · '+$('stops').textContent+' '+$('stopLabel').textContent+'</small></div><div class="reels">'+colors.map(id=>swatch(id)).join('')+'</div>';
  if(plan?.warnings.length)$('exportSummary').insertAdjacentHTML('afterend','<button id="warnCheck" class="text caution">Review design notes</button>');
  if($('warnCheck'))$('warnCheck').onclick=()=>{$('transfer').close();$('status').click();};
  focusDrive=devices.length===1?devices[0].id:'';
  $('transfer').showModal();$('exportBody').scrollTop=0;redrawDrives();send('scan');
}
const validName=name=>/^[A-Z0-9]{1,8}$/.test(name)&&!/^(CON$|PRN$|AUX$|NUL$|COM|LPT)/.test(name);
function transfer(drive){
  const name=$('jefName').value.trim().toUpperCase();
  if(!validName(name)){$('nameError').hidden=false;$('jefName').focus();return;}
  if(slicing||busy()||!settings||drag||invalid||!total)return;
  $('transfer').close();
  send('export',{settings,drive,name});
}
$('jefName').oninput=()=>$('nameError').hidden=true;
$('phoneSave').onclick=()=>transfer('');
$('transfer').onclose=()=>$('warnCheck')?.remove();
$('dismissExport').onclick=()=>$('transfer').close();
$('driveHelp').onclick=()=>{
  $('driveSteps').hidden=!$('driveSteps').hidden;
  if(!$('driveSteps').hidden)$('driveSteps').scrollIntoView({block:'nearest'});
};
$('refresh').onclick=()=>{send('scan');$('refresh').textContent='Checking…';setTimeout(()=>$('refresh').textContent='Refresh',700);};
const originalReceive=window.receive;
window.receive=m=>{
  if(m.type==='drives'){
    const previous=devices;
    devices=m.items;hasUsb=m.usb;
    if(devices.length===1 && !focusDrive)focusDrive=devices[0].id;
    if(initialDrive!==null && devices.length>previous.length && !$('transfer').open)toast('Removable drive found · Tap Export');
    initialDrive=devices.length;redrawDrives();return;
  }
  if(m.type==='linked'){
    focusDrive=m.drive;$('usbError').hidden=true;send('scan');return;
  }
  if(m.type==='error' && $('transfer').open){
    setBusy(false);dock.inert=false;$('usbError').textContent=m.message;$('usbError').hidden=false;$('usbError').scrollIntoView({block:'nearest'});return;
  }
  if(m.type==='transferred'){
    setBusy(false);dock.inert=false;
    const drive=devices.find(d=>d.id===m.drive);
    modal('Transfer verified','<div class="sent">'+icon('good')+'<h3>'+e(m.name)+'</h3><p>'+e(drive?.label||m.drive)+' · Embf5 / MyDesign</p></div><p>LaGnome read the file back and checked every byte. Eject the drive in Android Files before disconnecting.</p><p>On the 350E, select USB → MyDesign. Verify the hoop, run Trace and test on scrap.</p><button id="allDone" class="primary transferAction">Done</button>');
    bind('allDone',()=>{});return;
  }
  if(m.type==='recovered'){savedState=null;dirty(true);toast('Restored unsaved work · Files → Save project');return;}
  if(m.type==='back'){
    if($('manual').open)$('closeBook').click();
    else if($('transfer').open)$('transfer').close();
    else if($('dialog').open)$('dialog').close();
    else if(body.classList.contains('expanded'))body.classList.remove('expanded');
    else if(sheet)collapseSheet();
    else if(body.classList.contains('playback'))collapsePlayer();
    else if(playing)pause();
    else send('close');
    return;
  }
  if(m.type==='image'){loadingPhone=true;sheet='';body.dataset.sheet='';body.classList.remove('expanded');collapsePlayer();}
  originalReceive(m);
  if(m.type==='image'){
    loadingPhone=false;panelBtns.forEach(btn=>active(btn,false));
    $('filename').textContent=source.demo?'Sample · '+$('filename').textContent.replace(/\.[^.]+$/,''):$('filename').textContent;
    $('chooseZone').textContent='Trace';
  }
  dock.inert=busy();
};
// Pinch around the current two-finger midpoint. Abort any provisional move before
// zooming so a two-finger gesture can never shift the design or skip a shape.
const fingers=new Map();
let pinching=false, previousPair;
function pair(){
  const [a,b]=[...fingers.values()];
  return {x:(a.x+b.x)/2,y:(a.y+b.y)/2,length:Math.max(1,Math.hypot(a.x-b.x,a.y-b.y))};
}
for(const type of ['pointerdown','pointermove','pointerup','pointercancel'])canvas.addEventListener(type,ev=>{
  if(ev.pointerType!=='touch')return;
  if(type==='pointerdown'){
    fingers.set(ev.pointerId,local(ev));
    if(fingers.size===2){
      if(drag)cancelGesture();
      pinching=true;previousPair=pair();
      for(const id of fingers.keys())canvas.setPointerCapture(id);
    }
  }
  if(pinching){
    ev.stopImmediatePropagation();
    if(type==='pointermove' && fingers.size===2 && fingers.has(ev.pointerId)){
      fingers.set(ev.pointerId,local(ev));
      const now=pair();
      changeZoom(now.length/previousPair.length,previousPair);
      pan.x+=now.x-previousPair.x;pan.y+=now.y-previousPair.y;previousPair=now;
    }
  }
  if(type==='pointermove' && fingers.has(ev.pointerId))fingers.set(ev.pointerId,local(ev));
  if(type==='pointerup'||type==='pointercancel'){
    fingers.delete(ev.pointerId);
    if(!fingers.size)pinching=false;
    else if(fingers.size===2)previousPair=pair();
  }
},true);
window.addEventListener('blur',()=>{fingers.clear();pinching=false;pause();});
document.addEventListener('focusin',ev=>{
  if(ev.target.matches('input:not([type=checkbox],[type=range])')){
    if(inspector.contains(ev.target))body.classList.add('expanded');
    setTimeout(()=>ev.target.scrollIntoView({block:'nearest'}),350);
  }
});
$('profile').setAttribute('aria-label','Embroidery profile');
$('sheetTitle').setAttribute('title','Tap or swipe up to expand');
redrawDrives();
