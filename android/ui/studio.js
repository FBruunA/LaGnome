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
let phoneDocument=0, draftRevision=0, draftStatus='', recoveredWork=false, rescueAvailable=false;
let pendingTransfer=null, sampleTried=false;
const mascot=$('mascot');
q('.brand').innerHTML='<div class="wordmark">LaGnome</div>';
q('.brand').prepend(mascot);
q('.wordmark').append(q('.document'));
q('.brand').setAttribute('role','button');
q('.brand').tabIndex=0;
q('.brand').setAttribute('aria-haspopup','dialog');
q('.brand').onkeydown=ev=>{
  if(ev.key==='Enter'||ev.key===' '){ev.preventDefault();fileMenu();}
};
$('modeBar').prepend($('viewmode'));
$('home').hidden=true;
$('canvasPhone').onclick=()=>chooseCanvas();
$('zoomText').setAttribute('aria-label','Fit hoop');
workspace.prepend($('modeBar'));
for (const id of ['compare','splitHandle','quickSimplify']) $(id).classList.remove('desktopOnly');
$('measureBar').append($('compare'),q('.zoom'));
$('viewport').after($('measureBar'));
$('measureBar').after($('phoneInfo'));
$('phoneTrack').prepend($('previous'),$('play'),$('next'),$('scrubber'));
q('.player').prepend($('phoneTrack'));
q('.player').append($('status').closest('.stats'));
inspector.prepend($('sheetTitle'),$('setupJump'));
$('files').before(...panelBtns,$('catalogue'));
compose('catalogue','catalogue','Saved');
$('catalogue').setAttribute('aria-label','Saved designs · Catalogue');
$('catalogue').setAttribute('aria-haspopup','dialog');
compose('tryFabricPhone','cloth','Try on fabric');
compose('fpPick','gallery','Gallery');
compose('reviewFabric','cloth','Try on fabric');
compose('reviewSheet','sheet','Run sheet');
compose('trySample','browse','Try a fill');
$('expandSheet').insertAdjacentHTML('beforeend',icon('down'));
for(const [id,name,label] of [['gallery','gallery','Gallery'],['files','folder','Files'],['options','tools'],['closeSheet','down'],['dismissExport','close'],['playerTools','down'],['phoneSave','phone','Save JEF to Files'],['export','send','Export']]) compose(id,name,label);
$('export').setAttribute('aria-label','Export JEF to USB or Files');
for(const [id,label] of Object.entries({undo:'Undo',redo:'Redo',home:'Fit hoop',previous:'Previous color',next:'Next color',play:'Play or pause',zoomIn:'Zoom in',zoomOut:'Zoom out',close:'Close',rotate:'Rotate',center:'Center design',mirror:'Mirror'})) $(id).setAttribute('aria-label',label);
threadButton.querySelector('.icon').innerHTML=svg.spool;
q('.viewmode [data-view=artwork]').innerHTML=icon('image')+'Arrange';
$('sheetTitle').after($('traceTools'));
$('zoneList').querySelector('.listHint').textContent='Tap an area to select it or use Skip to leave it out.';
$('zoneInputs').prepend($('patternTiles'));
$('zoneSelection').querySelector('.heading').after($('zoneMeasures'));
$('zoneReset').textContent='Reset style';
$('clearPick').textContent='Deselect';
$('outlineHelp').after(q('#zoneSelection .selectionActions'));
$('clearPick').before($('zoneReset'));
$('zoneList').before($('chooseZone').parentElement);
$('zoneList').after($('includeAll'));
// Keep the same controls and event handlers in reach throughout the fill list.
// The strip sticks inside the selection so swatches above it stay unobstructed.
$('zoneSelection').prepend($('selectionStrip'));
$('selectionStrip').prepend($('pickAgain'),$('areaColor'));
compose('pickAgain','right','Colors');
$('pickAgain').setAttribute('aria-label','Back to colors and areas');
$('areaColor').setAttribute('aria-haspopup','dialog');
// The first color change adds grouping controls above the list. Return to the
// same editing surface once the new stitch plan and thread label are ready.
let colorReturn=null;
$('areaColor').addEventListener('click',()=>{
  if(!$('dialog').open)return;
  colorReturn=$('fillJump').getAttribute('aria-controls')==='zoneSelection'&&!$('fillJump').hidden
    ?jumpToFills:scrollSelection;
  $('dialog').addEventListener('close',updateSelected,{once:true});
});
$('zonePanel').addEventListener('scroll',syncFillJump,{passive:true});
function syncFillJump(){
  if(sheet!=='zonePanel'||$('zoneSelection').hidden)return;
  const button=$('fillJump');
  button.hidden=$('zoneInputs').hidden||$('patternTiles').hidden;
  if(button.hidden)return;
  const tiles=$('patternTiles').getBoundingClientRect(),top=$('selectionStrip').getBoundingClientRect().bottom;
  const inFills=tiles.top<=top+16 && tiles.bottom>top;
  const target=inFills?'zoneSelection':'patternTiles';
  if(button.getAttribute('aria-controls')===target&&button.querySelector('svg'))return;
  button.setAttribute('aria-controls',target);
  button.setAttribute('aria-label',inFills?'Area settings':'Choose a fill pattern');
  compose('fillJump',inFills?'trace':'browse',inFills?'Areas':'Fills');
}
function jumpToFills(){
  if(sheet!=='zonePanel'||$('zoneInputs').hidden||$('patternTiles').hidden)return;
  const panel=$('zonePanel');
  panel.scrollTop+=$('patternTiles').getBoundingClientRect().top-panel.getBoundingClientRect().top
    -$('selectionStrip').offsetHeight-6;
  syncFillJump();
}
$('fillJump').onclick=()=>{
  if($('fillJump').getAttribute('aria-controls')==='zoneSelection'){scrollSelection();syncFillJump();}
  else jumpToFills();
};
function updateSelected(){
  if(sheet!=='zonePanel'||$('zoneSelection').hidden)return;
  const shapes=selectedShapes(), count=shapes.length;
  if(!count)return;
  const kept=shapes.reduce((n,t)=>n+!t.excluded,0);
  const detail=kept===count?(count===1?'Area #'+(shapes[0].region+1):fmt(count)+' areas'):
    kept?fmt(kept)+' of '+fmt(count)+' kept':fmt(count)+' skipped';
  const button=$('areaColor'), name=button.querySelector('strong')?.textContent||'Thread';
  // The assigned spool and count are already visible in the strip. Keep the
  // live region for screen readers, showing the original color after a remap.
  const original=shapes.every(t=>t.source===shapes[0].source)&&sourceName(shapes[0])!==name;
  $('zoneTitle').parentElement.classList.toggle('spokenOnly',!original);
  button.classList.toggle('longThread',name.length>10);
  button.dataset.selection=detail;
  button.setAttribute('aria-label',detail+' · '+name+(button.disabled?' · Single thread':' · Change color'));
  if(colorReturn&&!slicing&&!$('dialog').open){
    colorReturn();
    colorReturn=null;
  }
  syncFillJump();
}
new MutationObserver(updateSelected).observe($('areaColor'),{childList:true});
function phoneDirty(value,committed){
  if(committed){
    draftRevision++;
    draftStatus=value?'Saving a private draft…':'';
    refreshDraft();
  }
  send('dirty',{value,document:phoneDocument,revision:draftRevision,
    ...(value && committed?{settings}:{})});
}
function refreshDraft(){
  const text=draftStatus || (source?.demo?'Sample design':source?.project?'Saved project':'Original artwork');
  if($('draftStatus'))$('draftStatus').textContent=text;
  q('.brand').setAttribute('aria-label',$('filename').textContent+' · '+text+' · Files and help');
}
function expandTools(open){
  body.classList.toggle('expanded',open);
  $('expandSheet').setAttribute('aria-expanded',String(open));
  $('expandSheet').setAttribute('aria-label',(open?'Collapse ':'Expand ')+$('sheetName').textContent);
}
function phonePanel(name) {
  if(loadingPhone)return;
  colorReturn=null;
  sheet=name;body.dataset.sheet=name;
  $('sheetName').textContent=({zonePanel:'Zones',setup:'Setup',sequence:'Threads'})[name];
  $('sheetTitle').classList.remove('dragging');
  expandTools(false);
  $(name).scrollTop=0;
  if(name==='setup')requestAnimationFrame(markSetup);
  pause();collapsePlayer();scheduleDraw();
}
function collapseSheet() {
  if(!sheet)return;
  loadingPhone=true;showPanel('setup');loadingPhone=false;
  sheet='';body.dataset.sheet='';expandTools(false);
  panelBtns.forEach(btn=>active(btn,false));
  if(view==='trace')setView('stitches');
  scheduleDraw();
}
$('doneSheet').onclick=$('doneZones').onclick=$('closeSheet').onclick=collapseSheet;
const jumpButtons=all('#setupJump [data-jump]');
const jumpSection=b=>$(b.dataset.jump).closest('section');
function markSetup(){
  if(sheet!=='setup')return;
  const panel=$('setup'), top=panel.getBoundingClientRect().top;
  let chosen=jumpButtons[0];
  for(const button of jumpButtons)if(jumpSection(button).getBoundingClientRect().top<=top+14)chosen=button;
  if($('advanced').open && panel.scrollTop+panel.clientHeight>=panel.scrollHeight-4)chosen=jumpButtons[jumpButtons.length-1];
  for(const button of jumpButtons)active(button,button===chosen);
}
for(const button of jumpButtons)button.onclick=()=>{
  if(button.dataset.jump==='advanced')$('advanced').open=true;
  const panel=$('setup');
  panel.scrollTop+=jumpSection(button).getBoundingClientRect().top-panel.getBoundingClientRect().top;
  markSetup();
};
$('setup').addEventListener('scroll',markSetup,{passive:true});
for(const btn of panelBtns) btn.addEventListener('click',ev=>{
  if(sheet===btn.dataset.panel) {ev.stopImmediatePropagation();collapseSheet();}
  else if(btn.dataset.panel!=='zonePanel' && view==='trace')setView('stitches');
},true);
$('patternTiles').addEventListener('click',ev=>{ if(ev.target.closest('[data-motif-choice]')) setView('stitches'); });
$('zonePattern').addEventListener('change',()=>setView('stitches'));
let sheetSwiped=false;
$('sheetTitle').addEventListener('pointerdown',ev=>{
  if(ev.target.closest('#closeSheet,#doneSheet'))return;
  sheetSwiped=false;
  const start=ev.clientY;
  $('sheetTitle').setPointerCapture(ev.pointerId);
  $('sheetTitle').onpointerup=up=>{
    let dy=up.clientY-start;
    sheetSwiped=Math.abs(dy)>25;
    if(dy>36 && !body.classList.contains('expanded'))collapseSheet();
    else if(Math.abs(dy)>25)expandTools(dy<0);
  };
});
// Moving the sheet on pointerup would retarget Android's subsequent tap to a
// switch or field that has just moved under the finger.
$('sheetTitle').onclick=ev=>{
  if(ev.target.closest('#closeSheet,#doneSheet')||ev.detail&&sheetSwiped)return;
  expandTools(!body.classList.contains('expanded'));
};
$('measure').onclick=()=>$('status').click();
$('spec').onclick=()=>setupButton.click();
$('tryFabricPhone').onclick=()=>{pause();fabric.open();};
let exportDraft=null;
function leaveExport(){
  exportDraft={name:$('jefName').value,drive:focusDrive};
  $('transfer').close();
}
$('reviewFabric').onclick=()=>{leaveExport();$('tryFabricPhone').click();};
$('reviewSheet').onclick=()=>{leaveExport();showSheet(!!plan?.warnings?.length);};
$('modalBody').addEventListener('click',ev=>{
  if(ev.target.closest('[data-seek]')){
    collapseSheet();
    body.classList.add('playback');
    $('playerTools').setAttribute('aria-expanded','true');
  }
});
$('trySample').onclick=()=>{
  if(!stableTrace())return;
  const petals=bySource(1);
  sampleTried=true;
  openAreas();
  if(!petals.length)return;
  $('multiPick').checked=false;
  selectAreas(petals);
  requestAnimationFrame(jumpToFills);
};
function phonePreview(){
  const preview=view==='stitches' && !!plan && !!total;
  const starter=source?.demo && /^Blue[ -]Garden/i.test(source.project||source.name) && !sampleTried && !comparing;
  $('trySample').hidden=!starter || view!=='stitches';
  $('trySample').disabled=!preview || slicing || !!drag;
  $('compare').hidden=view!=='stitches' || starter;
  $('compare').disabled=!preview || slicing || !!drag || !image?.naturalWidth;
  $('splitHandle').hidden=!preview || !comparing || !!drag?.preview;
  $('tryFabricPhone').disabled=!plan || !total || slicing || !!drag;
}
function phoneStats(){
  if(!settings)return;
  const extent=slicing?null:extents(traced);
  $('measure').innerHTML=icon('ruler')+'<span>'+e(extent?extent.size:dimensions(size(settings)))+(extent?'':' artwork')+'</span>';
  const status=slicing?'Slicing':invalid?'Check design':plan?.warnings?.length?'Review notes':'Design checks';
  $('measure').setAttribute('aria-label',$('measure').textContent+' · '+status);
  $('status').setAttribute('aria-label',status);
  const profile=$('profile').selectedOptions[0]?.textContent || 'Auto';
  $('spec').setAttribute('aria-label','Hoop '+settings.hoop+' · '+profile+' · Open Setup');
  $('spec').innerHTML=icon('hoop')+'<span>Hoop '+settings.hoop+'<small>'+e(profile)+'</small></span>'+icon('down');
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
  if(busy()||document.querySelector('dialog[open]'))return;
  pause();
  modal('Files & help',
    '<div class="phoneDocument">'+icon('hoop')+'<div><b>'+e($('filename').textContent)+'</b><small id="draftStatus" role="status"></small></div></div>'+
    (rescueAvailable?item('rescue','warning','Save unopened recovery file','LaGnome couldn’t open this draft. Keep a copy to try later.'):'')+
    item('keepProject','save','Save project','Keep an editable .loom copy')+
    item('myDesigns','catalogue','Catalogue','Save, back up or restore designs on this device')+
    item('keepArt','trace','Save traced SVG')+
    '<h3>Open a design</h3>'+
    item('pickPhoto','gallery','Choose from gallery','Share only the photo you pick')+
    item('browse','folder','Open from Files','Artwork, SVG or a .loom project')+
    item('samples','image','Sample designs')+
    '<h3>Learn & explore</h3>'+item('useHelp','help','Your first design')+
    item('fieldGuide','machine','Janome 350E guide')+
    '<p class="phoneFoot">LaGnome __ANDROID_VERSION__ · Android · Offline</p>');
  refreshDraft();
  if(rescueAvailable)bind('rescue',()=>send('rescue'));
  bind('myDesigns',catalogue.show);
  bind('pickPhoto',()=>$('gallery').click());bind('browse',()=>$('open').click());
  bind('keepProject',()=>fileAction('save'));bind('keepArt',()=>fileAction('svg'));
  bind('samples',sampleMenu);bind('useHelp',helpPhone);bind('fieldGuide',()=>$('guide').click());
}
function sampleMenu(){
  modal('Sample designs',item('blueDemo','spool','Blue Garden','Try a different fill on all eight blue petals')+
    item('mothDemo','image','Luna moth','Explore automatic color changes')+
    item('patternDemo','layers','Pattern sampler','Compare twelve fill patterns')+item('logoDemo','needle','LaGnome','Try the mascot'));
  for(const [id,cmd] of Object.entries({blueDemo:'garden',mothDemo:'demo',patternDemo:'sampler',logoDemo:'mascot'}))bind(id,()=>send(cmd));
}
function helpPhone(){
  modal('Your first design',
    '<h3>Start with a picture</h3><p>Tap Gallery for a photo, or Files for a logo or project. Android shares just the file you choose. Simple shapes work best. LaGnome keeps one private draft while you edit. Save before switching designs.</p>'+
    '<h3>Check the hoop</h3><p>Pick your hoop and fabric profile in Setup. Pinch to zoom. In Arrange, drag your picture to move it or pull a corner to resize. In Preview, dragging moves the view only.</p>'+
    '<h3>Try the blue petals</h3><p>Open Blue Garden. Tap Try a fill → Zigzag. Eight petals change at once. Undo restores Wave. For more than one color, choose Zones → Select multiple and tap your swatches. Swipe up at the panel title for more space.</p>'+
    '<h3>Review the thread order</h3><p>Changes slice automatically. Use Threads for spools and pauses. Expand the timeline with its arrow, choose a stitch and tap Pause here. Extra same-thread stops need testing on scrap.</p>'+
    '<h3>See the result</h3><p>In Preview, tap Compare and slide the divider between the original and the stitches. Try on fabric lets you place the design on a photo. Saving a preview PNG leaves the stitching plan untouched.</p>'+
    '<h3>Catalogue</h3><p>Tap Saved to open your device catalogue. Choose Save current to keep an editable design. Auto-add keeps a copy when you save a project or export a JEF. Back up writes a .loombook you can import on another device. Keep a backup before uninstalling.</p>'+
    '<h3>Save and transfer</h3><p>Files → Save project keeps a .loom copy. Export writes the machine file. Connect a 2 GB or smaller USB stick, select its Embf5/MyDesign folder and confirm the transfer. Wait for verification and eject in Android Files.</p>'+
    '<h3>Check on the 350E</h3><p>Confirm the hoop and use Trace on the machine. Test with stabilized scrap before sewing on your final fabric.</p>'+item('fullBook','machine','Open 350E guide'));
  bind('fullBook',()=>$('guide').click());
}
$('help').onclick=helpPhone;
$('options').onclick=()=>{
  modal('View tools',item('comparePhone','compare',comparing?'Close comparison':'Compare with original','Drag the divider to compare artwork and stitches')+
    item('clothMenu','cloth','Canvas fabric and color')+
    item('fabricPhoneMenu','gallery','Try on fabric','Place the design on a photo')+
    item('toggleGrid','grid',grid?'Hide grid':'Show grid')+
    item('toggleJump','jump',jumps?'Hide jump stitches':'Show jump stitches')+
    item('fitView','fit','Fit hoop')+item('redoPlan','layers','Slice again','Changes are sliced automatically')+
    item('checkPlan','good','Design checks',e($('dimensions').textContent))+
    item('helpView','help','Phone controls'));
  $('comparePhone').disabled=!plan || slicing || !total;
  $('fabricPhoneMenu').disabled=$('tryFabricPhone').disabled;
  bind('comparePhone',()=>{sampleTried=true;collapseSheet();setView('stitches');$('compare').click();});
  bind('clothMenu',()=>chooseCanvas());
  bind('fabricPhoneMenu',()=>$('tryFabricPhone').click());
  bind('toggleGrid',()=>$('grid').click());bind('toggleJump',()=>{setView('stitches');$('jumps').click();});
  bind('fitView',resetZoom);bind('redoPlan',()=>$('slice').click());
  bind('checkPlan',()=>$('status').click());bind('helpView',helpPhone);
};
$('usb').onclick=()=>{if(!settings)return;fileAction('export');};
function redrawDrives(){
  const linked=devices.some(d=>d.linked&&d.writable&&!d.duplicate);
  const label=devices.length?(linked?'Linked':'Drive found'):hasUsb?'Waiting':'USB';
  $('usb').innerHTML=icon('usb')+'<span>'+label+'</span>';
  $('usb').setAttribute('aria-label','USB · '+label+' · Export JEF');
  $('usb').classList.toggle('connected',!!devices.length);
  $('export').classList.toggle('hasDrive',linked);
  if(!$('transfer').open)return;
  const selected=devices.find(d=>d.id===focusDrive);
  const selectable=d=>d.writable&&!d.duplicate;
  $('driveList').innerHTML=devices.map((d,i)=>{
    const info=[d.id,d.bytes>0?(d.bytes/1e9).toFixed(1)+' GB':'',d.duplicate?'Duplicate ID':d.writable?(d.linked?'Linked':'Choose folder'):'Read-only'].filter(Boolean).join(' · ');
    return '<button class="driveRow" data-drive="'+i+'" aria-pressed="'+(d===selected)+'" '+(selectable(d)?'':'disabled')+'>'+icon('usb')+'<span>'+e(d.label)+'<small>'+e(info)+'</small></span>'+icon(d===selected?'check':'right')+'</button>';
  }).join('') || '<div class="noDrive">'+icon('usb')+'<span><b>'+(hasUsb?'Waiting for storage':'Connect a USB stick')+'</b><small>'+(hasUsb?'Check the drive in Android Files.':'Use a USB adapter and a stick up to 2 GB.')+'</small></span></div>';
  for(const button of all('[data-drive]'))button.onclick=()=>{
    focusDrive=devices[Number(button.dataset.drive)].id;$('usbError').hidden=true;redrawDrives();
  };
  let tips='';
  if(selected && selectable(selected)){
    tips='<p>Check the drive name. Android can also list SD cards.</p>';
    if(selected.bytes>2147483648)tips+='<p class="caution">Above the 350E’s 2 GB limit. Choose a smaller drive for the machine.</p>';
    if(!selected.linked){
      tips+='<p>Open <b>Embf5 → MyDesign</b> on the drive. If missing, create <b>Embf5</b> and open it. Tap <b>Use this folder → Allow</b>.</p><button class="primary transferAction" id="linkDrive">'+icon('folder')+'Choose USB folder</button>';
    }else{
      tips+='<p>Destination <b>Embf5 / MyDesign</b>. Missing folders will be created. Duplicate names get a number.</p>'+
        '<button class="primary transferAction" id="writeDrive">'+icon('usb')+'Send to '+e(selected.label)+'</button>'+
        '<div class="relink"><button class="text" id="linkDrive">Change folder</button><button class="text" id="forgetDrive">Forget access</button></div>';
    }
  } else if(devices.some(d=>d.duplicate))tips='<p class="caution">Two drives share the same ID. Disconnect one, then refresh.</p>';
  else if(devices.length && !devices.some(selectable))tips='<p class="caution">This storage is read-only. Connect a writable drive or save to Files.</p>';
  else if(devices.length)tips='<p>Select a writable drive. USB sticks and SD cards can both appear here.</p>';
  $('usbAdvice').innerHTML=tips;
  if($('linkDrive'))$('linkDrive').onclick=()=>send('link',{drive:focusDrive});
  if($('forgetDrive'))$('forgetDrive').onclick=()=>send('forget',{drive:focusDrive});
  if($('writeDrive'))$('writeDrive').onclick=()=>transfer(focusDrive);
}
function exportSheet(retry=null){
  if(!settings||slicing||busy()||drag||invalid||!total)return;
  pause();
  const design=recoveredWork?source.name:source.demo && $('filename').textContent.startsWith('Sample · ')?source.project||source.name:$('filename').textContent;
  const stem=design.replace(/\.[^.]*$/,'').replace(/[^a-z0-9]/gi,'').toUpperCase().slice(0,8);
  const draft=retry??exportDraft;
  $('jefName').value=draft?.name??(validName(stem)?stem:'DESIGN');
  $('nameError').hidden=$('usbError').hidden=$('driveSteps').hidden=true;
  $('jefName').removeAttribute('aria-invalid');
  $('driveHelp').setAttribute('aria-expanded','false');
  const colors=[...new Set(sections.map(s=>s.id))];
  $('exportSummary').innerHTML='<div><b>Hoop '+settings.hoop+' · '+e($('measure').innerText.trim())+'</b><small>'+fmt(total)+' stitches · '+colors.length+' '+(colors.length===1?'spool':'spools')+' · '+$('stops').textContent+' '+$('stopLabel').textContent+'</small></div><div class="reels">'+colors.map(id=>swatch(id)).join('')+'</div>';
  const warnings=plan?.warnings?.length;
  compose('reviewSheet',warnings?'warning':'sheet',warnings?'Review notes':'Run sheet');
  $('reviewSheet').classList.toggle('caution',!!warnings);
  focusDrive=draft?.drive || (devices.length===1?devices[0].id:'');
  $('transfer').showModal();$('exportBody').scrollTop=0;redrawDrives();send('scan');
}
const validName=name=>/^[A-Z0-9]{1,8}$/.test(name)&&!/^(CON$|PRN$|AUX$|NUL$|COM|LPT)/.test(name);
function transfer(drive){
  const name=$('jefName').value.trim().toUpperCase();
  if(!validName(name)){$('nameError').hidden=false;$('jefName').setAttribute('aria-invalid','true');$('jefName').focus();return;}
  if(slicing||busy()||!settings||drag||invalid||!total)return;
  pendingTransfer=exportDraft={drive:focusDrive,name};
  $('transfer').close();
  send('export',{settings,drive,name});
}
$('jefName').oninput=()=>{$('nameError').hidden=true;$('jefName').removeAttribute('aria-invalid');};
$('phoneSave').onclick=()=>transfer('');
$('dismissExport').onclick=leaveExport;
$('driveHelp').onclick=()=>{
  $('driveSteps').hidden=!$('driveSteps').hidden;
  $('driveHelp').setAttribute('aria-expanded',String(!$('driveSteps').hidden));
  if(!$('driveSteps').hidden)$('driveSteps').scrollIntoView({block:'nearest'});
};
$('refresh').onclick=()=>{send('scan');$('refresh').textContent='Checking…';setTimeout(()=>$('refresh').textContent='Refresh',700);};
const originalReceive=window.receive;
window.receive=m=>{
  if(m.type==='draft'){
    if(m.document!==phoneDocument || m.revision!==draftRevision)return;
    draftStatus=m.ok?(m.stored?'Private draft · Save a project to keep it':''):
      m.stored?'Draft unavailable · Save a project now':'Couldn’t remove the old draft';
    refreshDraft();
    if(!m.ok)toast(draftStatus);
    return;
  }
  if(m.type==='rescue'){
    rescueAvailable=m.available;
    if(rescueAvailable)toast('A draft couldn’t open · Save its copy in Files');
    return;
  }
  if(m.type==='drives'){
    const previous=devices;
    devices=m.items.map((d,i)=>({...d,duplicate:m.items.some((o,j)=>i!==j && o.id.toUpperCase()===d.id.toUpperCase())}));hasUsb=m.usb;
    if(devices.length===1 && !focusDrive)focusDrive=devices[0].id;
    if(initialDrive!==null && devices.length>previous.length && !$('transfer').open)toast('Removable drive found · Tap Export');
    initialDrive=devices.length;redrawDrives();return;
  }
  if(m.type==='linked'){
    focusDrive=m.drive;$('usbError').hidden=true;send('scan');return;
  }
  if(pendingTransfer && (m.type==='error' && m.id==null || ['cancel','transferred','success','image'].includes(m.type))){
    const retry=pendingTransfer;
    pendingTransfer=null;
    if(m.type==='error'||m.type==='cancel'){
      setBusy(false);dock.inert=false;
      exportSheet(retry);
      if(m.type==='cancel')return;
    }
  }
  if(m.type==='error' && m.id==null && $('transfer').open){
    setBusy(false);dock.inert=false;$('usbError').textContent=m.message;$('usbError').hidden=false;$('usbError').scrollIntoView({block:'nearest'});return;
  }
  if(m.type==='transferred'){
    setBusy(false);dock.inert=false;
    const drive=devices.find(d=>d.id===m.drive);
    modal('Transfer verified','<div class="sent">'+icon('good')+'<h3>'+e(m.name)+'</h3><p>'+e(drive?.label||m.drive)+' · Embf5 / MyDesign</p></div>'+(m.catalogueWarning?'<p class="caution">Transfer succeeded. '+e(m.catalogueWarning)+'</p>':'')+'<p>LaGnome read the file back and checked every byte. Eject the drive in Android Files before disconnecting.</p><p>On the 350E, select USB → MyDesign. Verify the hoop, run Trace and test on scrap.</p><button id="allDone" class="primary transferAction">Done</button>');
    bind('allDone',()=>{});return;
  }
  if(m.type==='recovered'){
    savedState=null;dirty(true);recoveredWork=true;
    draftStatus='Recovered draft · Save a project to keep it';
    $('filename').textContent='Recovered · '+source.name;
    refreshDraft();toast('Restored unsaved work · Files → Save project');return;
  }
  if(m.type==='back'){
    if($('fabricTry').open)fabric.back();
    else if($('library').open)catalogue.back();
    else if($('manual').open)$('closeBook').click();
    else if($('transfer').open)leaveExport();
    else if($('dialog').open)$('dialog').close();
    else if(body.classList.contains('expanded'))expandTools(false);
    else if(sheet)collapseSheet();
    else if(body.classList.contains('playback'))collapsePlayer();
    else if(playing)pause();
    else if(comparing)setComparison(false);
    else send('close');
    return;
  }
  if(m.type==='image'){
    phoneDocument++;draftRevision=0;recoveredWork=false;sampleTried=false;draftStatus='';exportDraft=null;
    loadingPhone=true;sheet='';body.dataset.sheet='';expandTools(false);collapsePlayer();
  }
  if(m.type==='success' && m.saved){recoveredWork=false;sampleTried=true;}
  originalReceive(m);
  if(m.type==='image'){
    loadingPhone=false;panelBtns.forEach(btn=>active(btn,false));
    $('filename').textContent=source.demo?'Sample · '+$('filename').textContent.replace(/\.[^.]+$/,''):$('filename').textContent;
    $('chooseZone').textContent='Trace';
  }
  if(m.type==='image' || m.type==='success' && m.saved)refreshDraft();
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
    if(inspector.contains(ev.target))expandTools(true);
    setTimeout(()=>ev.target.scrollIntoView({block:'nearest'}),350);
  }
});
$('profile').setAttribute('aria-label','Embroidery profile');
$('sheetTitle').setAttribute('title','Tap or swipe up to expand');
redrawDrives();
