(() => {
'use strict';
const $ = id => document.getElementById(id);
const all = selector => [...document.querySelectorAll(selector)];
const desktop = !$('dock');
document.documentElement.classList.toggle('desktop',desktop);
const svg = {
  compare:'<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M12 2v20M3 16l5-5 4 4m3-7h3m-3 4h3m-3 4h3"/><circle cx="7.5" cy="8" r="1"/>',
  split:'<path d="M8 8l-4 4 4 4M16 8l4 4-4 4M12 4v16"/>',
  browse:'<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M6 9c4-5 8 5 12 0M6 15c4-5 8 5 12 0"/>',
  sheet:'<path d="M5 4a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1Z"/><path d="M9 8h6m-6 4h6m-6 4h3"/>',
  cloth:'<path d="m3 6 6-3a3 3 0 0 0 6 0l6 3 1 6-5-1v10H7V11l-5 1Z"/><path d="M10 15h4m-4 3h4" stroke-dasharray="1 2"/>',
  catalogue:'<rect x="3" y="3" width="7" height="7" rx="1.6"/><rect x="14" y="3" width="7" height="7" rx="1.6"/><rect x="3" y="14" width="7" height="7" rx="1.6"/><rect x="14" y="14" width="7" height="7" rx="1.6"/>',
  star:'<path d="m12 2 3.13 6.35 7.01 1.02-5.07 4.94 1.2 6.98L12 18l-6.27 3.29 1.2-6.98-5.07-4.94 7.01-1.02Z"/>',
  search:'<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>',
  dots:'<path stroke-width="3.6" d="M5 12h.1M12 12h.1M19 12h.1"/>',
  trace:'<path d="M5 8v9h10M8 5a11 11 0 0 1 11 11"/><rect x="3" y="3" width="5" height="5" rx="1"/><rect x="16" y="16" width="5" height="5" rx="1"/>',
  folder:'<path d="M3 19V5a1 1 0 0 1 1-1h5l2 3h8a2 2 0 0 1 2 2v2M3 19l3-8h16l-3 9H4a1 1 0 0 1-1-1Z"/>',
  save:'<path d="M4 3h12l5 5v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4Z M7 3v6h9V3M7 21v-8h10v8"/>',
  undo:'<path d="M3 11h11a6 6 0 0 1 0 12" transform="translate(0 -3)"/><path d="m8 3-5 5 5 5"/>',
  redo:'<path d="M21 8H10a6 6 0 0 0 0 12M16 3l5 5-5 5"/>',
  help:'<circle cx="12" cy="12" r="9.4"/><path d="M9 9a3 3 0 1 1 4.7 2.45c-1.6 1-1.7 1.4-1.7 2.4m0 3h.01"/>',
  machine:'<path d="M2 17h15l-2-6H7v2H3V5h15a3 3 0 0 1 3 3v12H2zM5 13v3m6-11V2m-2 0h4m4 6h1"/>',
  download:'<path d="M12 3v12m5-5-5 5-5-5M4 15v5h16v-5"/>',
  image:'<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m4 18 5-5 3 3 5-6 4 4"/>',
  needle:'<path d="M3 21 16 4q2.5-3 4.4-1c1.5 1.6.1 3.5-1.5 5Z M17 6l1-1M17 7c1 6-7 12 3 13"/>',
  grid:'<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18m6-18v18M3 9h18M3 15h18"/>',
  jump:'<path stroke-dasharray="3 3" d="M4 16q8-21 16 0"/><circle cx="4" cy="18" r="2"/><circle cx="20" cy="18" r="2"/>',
  minus:'<path d="M5 12h14"/>', plus:'<path d="M5 12h14M12 5v14"/>',
  fit:'<path d="M3 9V4h5m8 0h5v5M3 15v5h5m8 0h5v-5"/><rect x="8" y="8" width="8" height="8" rx="1"/>',
  previous:'<path fill="currentColor" d="M18 5 8 12l10 7Z"/><path d="M5 5v14"/>',
  next:'<path fill="currentColor" d="m6 5 10 7-10 7Z"/><path d="M19 5v14"/>',
  play:'<path fill="currentColor" d="M7 4v16l13-8Z"/>',
  pause:'<rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/>',
  ruler:'<path d="M3 7h18v10H3zM7 7v4m5-4v6m5-6v4"/>',
  spool:'<path d="M5 3h14M5 21h14M7 3v18M17 3v18M7 9l10-4m-10 9 10-4m-10 9 10-4"/>',
  controls:'<path d="M3 7h4m6 0h8M3 17h9m6 0h3"/><circle cx="10" cy="7" r="3"/><circle cx="15" cy="17" r="3"/>',
  layers:'<path d="m2 8 10-5 10 5-10 5ZM2 12l10 5 10-5M2 16l10 5 10-5"/>',
  expand:'<path d="M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5M4 4l5 5m6 6 5 5m-5-11 5-5M4 20l5-5"/>',
  link:'<path d="M9 15l6-6m-4-1 3.5-3.5a4 4 0 1 1 5.5 5.6l-3.3 3.3m-9.4-2.8-3.3 3.3A4 4 0 1 0 9.6 19.5L13 16"/>',
  center:'<circle cx="12" cy="12" r="7"/><path d="M2 12h4m12 0h4M12 2v4m0 12v4"/><circle cx="12" cy="12" r="1.5"/>',
  rotate:'<path d="M21 4v6h-6m6 0A9 9 0 1 0 20 16"/>',
  mirror:'<path d="M12 3v18" stroke-dasharray="3 3"/><path d="M8 5v14H2zm8 0v14h6Z"/>',
  close:'<path d="m6 6 12 12M6 18 18 6"/>', right:'<path d="m9 6 6 6-6 6"/>',
  up:'<path d="m6 15 6-6 6 6"/>', down:'<path d="m6 9 6 6 6-6"/>',
  check:'<path d="m5 12 5 5L20 6"/>',
  good:'<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
  warning:'<path d="M12 3 2 20h20Z M12 9v5m0 3h.01"/>',
  eye:'<path d="M2 12q10-15 20 0-10 15-20 0Z"/><circle cx="12" cy="12" r="3"/>',
  hide:'<path d="M2 12q10-15 20 0-10 15-20 0Z M3 3l18 18"/>',
  pin:'<path d="m14 3 7 7-2 2-1-1-5 5 .4 3.5L4 10l3.5.5 5-5-1-1zM9 15l-6 6"/>',
  drag:'<path d="M9 5h.02M15 5h.02M9 12h.02M15 12h.02M9 19h.02M15 19h.02" stroke-width="3.3"/>'
};
const icon = name => '<svg aria-hidden="true" class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">'+svg[name]+'</svg>';
all('[data-icon]').forEach(el => el.insertAdjacentHTML('afterbegin', icon(el.dataset.icon)));
const e = x => String(x).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"','&quot;');
const clone = x => JSON.parse(JSON.stringify(x));
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const round = x => Math.round(x * 10) / 10;
const fmt = n => n.toLocaleString();
const mm = (v, digits=1) => v.toLocaleString(undefined,{maximumFractionDigits:digits, useGrouping:false});
const fixed = (v,digits) => v.toLocaleString(undefined,{minimumFractionDigits:digits,maximumFractionDigits:digits,useGrouping:false});
const dimensions=([w,h])=>mm(w)+' × '+mm(h)+' mm';
const readNumber=input=> {
  const text=input.value.trim().replace(',','.');
  return /^[-+]?(?:[0-9]+[.]?[0-9]*|[.][0-9]+)$/.test(text)?Number(text):NaN;
};
// Native number controls can use an OS separator different from the webview.
// Keep decimal entry in the same locale as canvas values and accept either separator.
for (const el of all('.number input[type=number]')) {
  el.type='text'; el.inputMode='decimal'; el.classList.add('measurement');
  el.addEventListener('keydown',ev=>{
    if(!['ArrowUp','ArrowDown'].includes(ev.key)) return;
    ev.preventDefault();
    const v=readNumber(el);
    if (!Number.isFinite(v)) return;
    el.value=mm(clamp(v+(ev.key==='ArrowUp'?1:-1)*Number(el.step),Number(el.min),Number(el.max)),2);
    el.dispatchEvent(new Event('change'));
  });
}
function placementNote(message='') {
  $('placementNote').textContent=message;
  $('placementNote').hidden=!message;
}

const css = id => 'rgb('+(chart.get(id)?.rgb || [90, 90, 90]).join(',')+')';
const thread = id => chart.get(id)?.name || 'Unknown thread';
const hoops = {A:[126,110], B:[140,200], C:[50,50]};
const apple = /Mac/i.test(navigator.platform);
const mod = apple ? '⌘' : 'Ctrl+';
const send = (type, payload = {}) => window.ipc.postMessage(JSON.stringify({type, ...payload}));
function active(btn, yes) {
  btn.classList.toggle('active', yes);
  btn.setAttribute('aria-pressed', String(yes));
}
let chart = new Map(), defaults, settings, source, image, palette = [], selectedSource = null;
let plan = null, invalid = '', slicing = false, lastRequest = 0, sliceTimer, indicatorTimer;
let history = [], future = [], toastTimer, savedState, pendingSave;
function dirty(value=JSON.stringify(settings)!==savedState) {
  send('dirty', {value});
  if(desktop && value && arguments.length===0)send('draft',{settings});
  $('filename').classList.toggle('dirty',value);
}
let view = 'stitches', grid = true, jumps = false, zoom = 1, pan = {x:0, y:0};
let comparing=false, split=50, splitPointer=null;
let playing = false, position = 0, total = 0, sections = [], tickId, targetPosition;
let action = null;
function toast(message) {
  clearTimeout(toastTimer);
  $('toast').textContent = message;
  $('toast').hidden = false;
  toastTimer = setTimeout(() => $('toast').hidden = true, 3400);
}
function modal(title, content) {
  $('modalHeading').textContent = title;
  $('modalBody').innerHTML = content;
  $('modalBody').scrollTop = 0;
  if (!$('dialog').open) $('dialog').showModal();
}
$('close').onclick = () => $('dialog').close();
$('dialog').onclick = ev => {
  const b = $('dialog').getBoundingClientRect();
  if (ev.clientX < b.left || ev.clientX > b.right || ev.clientY < b.top || ev.clientY > b.bottom)
    $('dialog').close();
};
const numeric = ['width','height','x','y','colors','spacing','length','angle','scale','cleanup'];
const toggles = ['background','underlay'];
// Profiles govern six stitch settings. The fill motif is independent, so
// switching a profile and a motif in either order gives the same result.
const profileKeys = ['length','spacing','underlay','cleanup','mode','angle'];
const profiles = {
  auto:    [3,   .45, false, .6, 'both',     0, 'General starting point. Test on scrap fabric.'],
  woven:   [3,   .45, true,  .6, 'both',    30, 'Support filled areas with underlay.'],
  light:   [2.8, .60, false, .8, 'fill',    45, 'Wider spacing for a lighter fill.'],
  knit:    [2.6, .52, true,  .8, 'both',    45, 'Shorter stitches with a supporting underlay.'],
  towel:   [3,   .45, true,  1,  'both',    45, 'Skip tiny details on textured surfaces.'],
  logo:    [2.8, .40, true,  .6, 'both',     0, 'Denser fill with defined borders.'],
  outline: [2,   .45, false, .4, 'outline',  0, 'Follow borders without filling the interior.'],
};
$('profile').onchange = ev => {
  const values=profiles[ev.target.value];
  if (values) edit(s => profileKeys.forEach((key,i) => s[key]=values[i]), {profile:true});
};
$('advanced').ontoggle = () => {
  if ($('advanced').open) $('advanced').scrollIntoView({block:'nearest'});
};

const rotated = s => s.rotation % 180 !== 0;
function size(s) {
  const h = s.width * source.height / source.width;
  return rotated(s) ? [h, s.width] : [s.width, h];
}
// Keep the artwork inside the field when fitting. The user can set exact
// dimensions up to the field edge, so fitting does not silently crop artwork.
function fit(s, maximize = false) {
  const [hw, hh] = hoops[s.hoop];
  const [w, h] = size(s);
  const factor = Math.min((hw-4)/w, (hh-4)/h);
  if (maximize || w > hw || h > hh)
    s.width = clamp(Math.floor(s.width * factor * 10) / 10, 1, 200);
  clampPosition(s);
}
function clampPosition(s) {
  const [hw, hh] = hoops[s.hoop];
  const [w, h] = size(s);
  const mx = Math.max(0, Math.floor((hw - w) * 5) / 10);
  const my = Math.max(0, Math.floor((hh - h) * 5) / 10);
  s.x = clamp(round(s.x), -mx, mx);
  s.y = clamp(round(s.y), -my, my);
}
function layers() {
  const rows = settings.order.slice();
  palette.forEach((id, i) => {
    if (!rows.some(r => r.source === i)) rows.push({source:i, thread:id, enabled:true, pause:false, stops:0});
  });
  return rows;
}
let pendingExport=null, resumeFocus=null, startupFailure=null, traceSignature=null;
const busy=()=>!$('overlay').hidden;
const signature=s=>JSON.stringify([s.precise_trace,s.adaptive_trace,s.width,s.rotation,s.mirror,s.colors,s.background,s.cleanup,s.x,s.y,s.smoothing,
  s.order.filter(l=>!l.enabled).map(l=>l.source)]);
const stableTrace=()=>!slicing || signature(settings)===traceSignature;
function cancelExport() {
  if (pendingExport===null) return;
  pendingExport=null;
  toast('Design changed · Export cancelled');
}
document.addEventListener('input',ev=>{
  if (ev.target.matches('.measurement,#colors,[data-smoothing]')) cancelExport();
});
function fileAction(kind) {
  if (!settings || busy() || document.querySelector('dialog[open]')) return;
  if (drag || dragRow) { toast('Finish dragging, then '+(kind==='save'?'save.':'export.')); return; }
  if (kind==='export') {
    if (slicing) {
      pendingExport=lastRequest;
      toast('Export pending · Waiting for this preview');
      return;
    }
    if (invalid || !total) { $('status').click(); return; }
    pause();
  }
  if (kind==='save') pendingSave=JSON.stringify(settings);
  send(kind,{settings});
}
function setBusy(on) {
  if (on && !busy()) {
    pendingExport=null;
    pause();
    if (drag) cancelGesture();
    resumeFocus=document.activeElement;
    $('overlay').hidden=false;
    $('overlay').focus();
  }
  $('overlay').hidden=!on;
  for (const el of all('body > main,body > header,#startupError')) el.inert=on;
  if (!on && resumeFocus) {
    if (resumeFocus.isConnected) resumeFocus.focus({preventScroll:true});
    resumeFocus=null;
  }
}
function projectTitle(project) {
  $('filename').textContent=project || source.name;
  $('filename').title=project ? project+' · Artwork · '+source.name : source.name;
  $('sample').hidden=!!project || !source.demo;
}
function resetSummary(s,recolor=false) {
  const list=[];
  const count=(n,label)=>{ if(n) list.push(fmt(n)+' '+label+(n===1?'':'s')); };
  count(s.zones.length,'zone style');
  count(s.exclude.length,'skipped area');
  count(s.keep_background.length,'restored background area');
  count(s.area_threads.length,'area color');
  count(s.outline_areas.length,'outlined area');
  if (recolor && (s.order.length || s.multicolor)) list.push('thread settings');
  count(s.marks.length+(s.multicolor?.marks.length || 0),'pinned pause');
  return list.join(' · ');
}
function revisionNotice(message) {
  $('revisionNotice').hidden=!message;
  $('revisionText').textContent=message;
}
$('revisionUndo').onclick=()=>undo();
$('revisionClose').onclick=()=>revisionNotice('');
$('retry').onclick=()=>send('retry');
$('another').onclick=()=>send('open');
$('dismissFailure').onclick=()=>{ startupFailure=null; $('startupError').hidden=true; };
function confirmRetrace(prev,next,opts,description) {
  const canKeep=opts.profile && prev.cleanup!==next.cleanup;
  renderControls(true); dirty();
  modal(canKeep?'Keep your zone patterns?':'Retrace the artwork?',
    '<p>'+(canKeep?'The new profile changes detail cleanup from '+mm(prev.cleanup)+' to '+mm(next.cleanup)+' mm. ':'')+
    'Retracing resets the following edits.</p><p class="resetList">'+e(description)+'</p>'+
    (canKeep?'<p>Keep current cleanup to preserve shapes and local overrides. Other profile settings still apply. Review pauses after changing the stitch path.</p>':'')+
    '<div class="resetActions">'+(canKeep?'<button class="primary button" id="keepTrace">Keep current cleanup</button>':'')+
    '<button class="outline button" id="retrace">Retrace and reset</button><button class="button" id="cancelRetrace">Cancel</button></div>');
  const proceed=keep=>{
    $('dialog').close();
    if (keep) next.cleanup=prev.cleanup;
    edit(s=>Object.assign(s,next),{...opts,confirmed:true});
  };
  if (canKeep) $('keepTrace').onclick=()=>proceed(true);
  $('retrace').onclick=()=>proceed(false);
  $('cancelRetrace').onclick=()=>$('dialog').close();
  $(canKeep?'keepTrace':'cancelRetrace').focus();
}
function edit(apply, opts={}) {
  if (!settings || busy() || drag?.preview) return;
  const {keepMarks=false, at=null, immediate=false, merge=false}=opts;
  const prev=settings, next=clone(settings);
  apply(next);
  if (JSON.stringify(next)===JSON.stringify(prev)) { renderControls(); return; }
  const retrace=geometryChanged(next,prev);
  const recolor=paletteChanged(prev,next);
  const summary=resetSummary(prev,recolor);
  if (retrace && !opts.confirmed && (prev.zones.length || prev.exclude.length || prev.keep_background.length || prev.area_threads.length || prev.outline_areas.length || (recolor && (prev.order.length || prev.multicolor || prev.marks.length)) || (opts.profile && summary))) {
    confirmRetrace(prev,next,opts,summary); return;
  }
  revisionNotice('');
  if (recolor) {
    next.order=[];
    delete next.multicolor;
    selectedSource=null; palette=[];
  }
  if (retrace) {
    next.exclude=[]; next.zones=[]; next.area_threads=[]; next.keep_background=[]; next.outline_areas=[]; clearSelection();
  }
  const cleared=!keepMarks && (next.marks.length || (!opts.threadEdit && next.multicolor?.marks.length));
  if (!keepMarks) {
    next.marks=[];
    if (next.multicolor && !opts.threadEdit) next.multicolor.marks=[];
  }
  if (retrace && summary) revisionNotice('Retraced · Reset '+summary);
  else if (cleared) revisionNotice('Stitch path changed · Pinned pauses cleared');
  if (!merge) history.push(prev);
  if (history.length>100) history.shift();
  future=[]; settings=next;
  if (['x','y','width','rotation'].some(k=>prev[k]!==next[k])) placementNote();
  if (prev.hoop!==next.hoop) {
    resetZoom();
    placementNote('Hoop '+next.hoop+(prev.width!==next.width?' · Auto-fit to ':' · ')+dimensions(size(next)));
  }
  requestSlice(immediate,at);
}
function undo(redo = false) {
  const from = redo ? future : history, to = redo ? history : future;
  if (!from.length || busy() || drag) return;
  revisionNotice(''); placementNote();
  to.push(settings);
  const old = settings;
  settings = from.pop();
  if (geometryChanged(settings,old)) clearSelection();
  if (paletteChanged(settings,old)) palette = [];
  if (old.hoop !== settings.hoop) resetZoom();
  requestSlice(true);
}
function requestSlice(immediate = false, at = null) {
  pause();
  cancelExport();
  syncZoneStyles(settings);
  reflectExclusions();
  clearTimeout(sliceTimer);
  clearTimeout(indicatorTimer);
  slicing = true;
  invalid = '';
  targetPosition = at;
  const id = ++lastRequest;
  dirty();
  renderControls();
  updateStats();
  scheduleDraw();
  indicatorTimer = setTimeout(() => $('working').hidden = false, 220);
  sliceTimer = setTimeout(() => send('slice', {id,settings}), immediate ? 0 : 140);
}
function finishSlice(message) {
  if (message.id !== lastRequest) return;
  clearTimeout(indicatorTimer);
  $('working').hidden = true;
  slicing = false;
  plan = message.plan || null;
  invalid = message.invalid || message.message || '';
  if (message.palette) palette = message.palette;
  traceSignature=signature(settings);
  buildTrace(message.shapes || []);
  buildPaths();
  renderRunSteps();
  position = targetPosition === null ? total : clamp(targetPosition, 0, total);
  targetPosition = null;
  renderControls();
  updateStats();
  scheduleDraw();
  if (pendingExport===message.id) {
    pendingExport=null;
    if (drag || busy() || document.querySelector('dialog[open]')) toast('Export cancelled · Finish the current action first');
    else fileAction('export');
  }
}
function load(message) {
  pause();
  if ($('dialog').open) $('dialog').close();
  source=message;
  drag=null;
  dragRow=null;
  $('setup').inert=$('sequence').inert=false;
  image = new Image();
  image.onload = ()=>{updatePreviewTools();scheduleDraw();};
  image.src = source.url;
  projectTitle(message.project);
  if (!source.demo) startupFailure=null;
  $('startupError').hidden=!startupFailure;
  revisionNotice(''); placementNote();
  pendingExport=null; traceSignature=null;
  $('zoneSearch').value=''; $('zoneList').open=false;
  groupBy='source'; $('multiPick').checked=false; panMode=false; active($('pan'),false);
  settings = {...clone(defaults), smoothing:65, marks:[], exclude:[], zones:[], area_threads:[], keep_background:[], black_outline:false, outline_areas:[], precise_trace:false, pattern:'tatami', ...clone(message.settings)};
  settings.width=clamp(settings.width || 1, 1, 200);
  syncZoneStyles(settings);
  // A recovered document has no known on-disk baseline. Keep the dirty flag
  // through undo and re-slicing until a project save actually succeeds.
  savedState=message.recovered ? null : JSON.stringify(settings);
  if (message.recovered) toast('Recovered unsaved work · Save project to keep it');
  traced=[]; clearSelection();
  palette = []; plan = null; sections = []; total = position = 0;
  history = []; future = []; selectedSource = null;
  $('setup').scrollTop = $('sequence').scrollTop = 0;
  showPanel('setup');
  resetZoom();
  setComparison(false);
  setView('stitches');
  requestSlice(true);
}
window.receive = message => {
  if(message.type==='fabric'){fabric.receive(message);return;}
  if(catalogue.receive(message))return;
  if(message.type==='inspection' || (message.type==='error' && message.id>=inspectBase)){
    receiveInspection(message);return;
  }
  switch (message.type) {
    case 'recoveryWarning':toast(message.message);break;
    case 'init':
      chart = new Map(message.chart.map(t => [t.id,t]));
      defaults = message.defaults;
      rememberCanvas = !!message.rememberCanvas;
      if (message.canvas) {
        const {kind,rgb}=message.canvas;
        applySurface({kind,color:'#'+rgb.map(c=>c.toString(16).padStart(2,'0')).join('')});
      }
      break;
    case 'canvasWarning':
      toast('Canvas applied for this session. Couldn’t save the preference on this device.');
      break;
    case 'image': setBusy(false); load(message); break;
    case 'plan': finishSlice(message); break;
    case 'busy':
      $('operation').textContent = message.message;
      setBusy(true); break;
    case 'cancel': setBusy(false); break;
    case 'success':
      if (message.saved) { savedState=pendingSave; dirty(); if(message.project) projectTitle(message.project); }
      setBusy(false); toast(message.message);
      if(message.catalogueWarning)modal('Catalogue copy unavailable','<p>'+e(message.catalogueWarning)+'</p>');
      break;
    case 'error':
      if (message.id != null) finishSlice(message);
      else {
        setBusy(false);
        if (message.fallback) {
          if (!source) setBusy(true);
          startupFailure=message.message;
          $('openReason').textContent=message.message;
          $('startupError').hidden=false;
          break;
        }
        modal('Couldn’t complete the operation', '<p>'+e(message.message)+'</p>');
      }
      break;
  }
};
function showPanel(name) {
  const local=name==='zonePanel';
  $('zonePanel').hidden=!local;
  if (!local) clearSelection();
  quickSkip=false;
  active($('editZone'),true);
  active($('skipAreas'),false);
  scheduleDraw();
  all('[data-panel]').forEach(b => {
    const yes = b.dataset.panel === name;
    active(b, yes);
    $(b.dataset.panel).hidden = !yes;
  });
}
function renderControls(force=false) {
  const s = settings;
  const [width,height] = size(s);
  const preset=Object.entries(profiles).find(([,values]) => profileKeys.every((k,i)=>k==='cleanup'||s[k]===values[i]));
  $('profile').value=preset ? preset[0] : 'custom';
  $('pattern').value=s.pattern;
  const motif=$('pattern').selectedOptions[0]?.textContent || 'Unknown fill';
  $('profile').title=(preset ? preset[1][6] : 'Using your edits.')+' Changing profile keeps the selected fill pattern.';
  const gap = ['tatami','wave','ripple'].includes(s.pattern) ? 'spacing' : 'base spacing';
  $('profileHint').textContent=hasFill(s.mode)
    ? motif+' · '+fixed(s.spacing,2)+' mm '+gap+' · '+(s.underlay?'Underlay on':'No underlay')
    : (s.mode==='bean'?'Bean outline':'Outline only')+' · '+motif+' saved for fills';
  if (preset && preset[1][3]!==s.cleanup) $('profileHint').textContent+=' · Cleanup '+mm(s.cleanup)+' mm (adjusted)';
  $('profileZones').hidden=!s.zones.length;
  const localPatterns=new Set(s.zones.filter(z=>fixedKeys(z).includes('pattern')).map(zoneKey));
  const following=traced.filter(t=>!t.excluded && !localPatterns.has(zoneKey(t))).length;
  $('profileZones').textContent=s.zones.length+' customized · '+following+(following===1?' area follows':' areas follow')+' this pattern';
  $('adoptProfile').hidden=!s.zones.some(z=>fixedKeys(z).some(isProfileSetting));
  updateDimensions();
  for (const id of numeric) {
    const val = id === 'width' ? round(width) : id === 'height' ? round(height) : styleValue(s,id);
    if (force || document.activeElement !== $(id)) $(id).value = id==='colors'?val:mm(val,2);
  }
  toggles.forEach(id => $(id).checked = s[id]);
  $('blackOutline').checked=!!s.black_outline;
  $('blackOutline').indeterminate=!!s.outline_areas.length;
  $('borderNote').hidden=!(s.black_outline || s.outline_areas.length);
  $('borderNote').textContent=(s.black_outline?'Whole design':threadCount(s.outline_areas.length,'selected area'))+' · Black sews last and may add a color change.';
  all('[data-hoop]').forEach(b => active(b, b.dataset.hoop === s.hoop));
  all('[data-mode]').forEach(b => active(b, b.dataset.mode === s.mode));
  active($('mirror'), s.mirror);
  for (const id of ['angleRow','spacingRow','underlayRow']) $(id).hidden = !hasFill(s.mode);
  for (const input of smoothSliders) {
    const label=s.smoothing+'%';
    if (input.valueAsNumber!==s.smoothing) input.value=s.smoothing;
    input.style.setProperty('--level',label);
    input.setAttribute('aria-valuetext',label);
    $(input.id+'Value').value=label;
  }
  $('pattern').disabled=!hasFill(s.mode);
  $('scaleRow').hidden=!scalable(s);
  showMotif(s,false);
  $('zoneLink').innerHTML=icon('trace')+'Zones'+(s.zones.length?' ('+s.zones.length+')':'');
  renderZone();
  $('undo').disabled = !history.length;
  $('redo').disabled = !future.length;
  $('center').disabled = !s.x && !s.y;
  $('rotate').title = 'Rotate right 90° (R) · Current angle '+s.rotation+'°';
  $('save').disabled = !!drag;
  all('[data-adjust]').forEach(b => b.disabled = b.dataset.adjust < 0 ? s.colors <= 1 : s.colors >= 12);
  renderLayers();
}
for (const id of numeric) {
  $(id).oninput = () => { if (!busy()) dirty(true); };
  $(id).onchange = ev => {
    const el = ev.target;
    const entered=readNumber(el);
    if (busy() || !Number.isFinite(entered)) { renderControls(true); dirty(); return; }
    const precision = ['angle','colors','scale'].includes(id) ? 1 : id === 'spacing' ? 100 : 10;
    const value = Math.round(clamp(entered, Number(el.min), Number(el.max)) * precision) / precision;
    const placement=['width','height','x','y'].includes(id);
    if (placement) placementNote();
    edit(s => {
      if (id === 'width' || id === 'height') {
        const [w, h] = size(s), [hw,hh] = hoops[s.hoop];
        const max = Math.min(hw / w, hh / h);
        const scale = id === 'width' ? value / w : value / h;
        if (scale > max + .001) toast('Size limited to the hoop. Switch hoops for a larger design.');
        s.width = clamp(Math.floor(s.width * Math.min(scale, max) * 1000 + .00001) / 1000, 1, 200);
      } else if (id==='scale' && value===100) delete s.scale;
      else s[id] = value;
      clampPosition(s);
    });
    if (placement && !$('dialog').open) {
      const actual=id==='width'?size(settings)[0]:id==='height'?size(settings)[1]:settings[id];
      if (Math.abs(entered-actual)>.051)
        placementNote('Hoop limit · '+mm(entered,2)+' mm requested, '+mm(actual)+' mm applied');
    }
    renderControls(true); dirty();
  };
  $(id).onkeydown = ev => {
    if (ev.key === 'Enter') ev.target.blur();
    else if (ev.key === 'Escape') { ev.preventDefault(); renderControls(true); dirty(); ev.target.blur(); }
  };
}
toggles.forEach(id => $(id).onchange = () => edit(s => s[id] = $(id).checked));
$('blackOutline').onchange=()=>edit(s=>{s.black_outline=$('blackOutline').checked;s.outline_areas=[];},{immediate:true});
$('outlineZone').onchange=()=>{
  if(!stableTrace())return;
  const selected=activeShapes(), on=$('outlineZone').checked;
  edit(s=>{
    const zones=new Map(s.outline_areas.map(pair=>[pair.join('/'),pair]));
    for (const t of selected) {
      if(on)zones.set(zoneKey(t),[t.source,t.region]);else zones.delete(zoneKey(t));
    }
    s.outline_areas=[...zones.values()];
  },{immediate:true});
  setView('stitches');
};
all('[data-hoop]').forEach(b => b.onclick = () => {
  if (settings.hoop !== b.dataset.hoop) {
    edit(s => { s.hoop = b.dataset.hoop; fit(s); });
  }
});
all('[data-mode]').forEach(b => b.onclick = () => edit(s => s.mode = b.dataset.mode));
all('[data-panel]').forEach(b => b.onclick = () => {
  if(view==='trace') setView('stitches');
  showPanel(b.dataset.panel);
});
all('[data-view]').forEach(b => b.onclick = () => b.dataset.view==='trace' ? openAreas() : setView(b.dataset.view));
all('[data-adjust]').forEach(b => b.onclick = () => edit(s => s.colors = clamp(s.colors + Number(b.dataset.adjust), 1, 12)));
$('mirror').onclick = () => edit(s => s.mirror = !s.mirror);
$('rotate').onclick = () => edit(s => { s.rotation = (s.rotation+90) % 360; fit(s); });
$('center').onclick = () => edit(s => s.x = s.y = 0);
$('maximize').onclick = () => edit(s => { s.x = s.y = 0; fit(s, true); });
$('reset').onclick = () => edit(s => {
  delete s.multicolor;
  s.black_outline=false;s.outline_areas=[];
  delete s.scale;
  for (const k of ['mode','pattern','zones','smoothing','spacing','angle','length','colors','background','cleanup','underlay','order']) s[k] = clone(defaults[k]);
});
$('open').onclick = () => send('open');
$('save').onclick = () => fileAction('save');
$('save').disabled = true;
$('undo').onclick = () => undo();
$('redo').onclick = () => undo(true);
$('slice').onclick = () => {
  if (!settings) return;
  setView('stitches');
  requestSlice(true);
};
$('export').onclick = () => fileAction('export');
$('tryFabric').onclick = () => fabric.open();
$('swatches').onclick = () => showPanel('sequence');
$('auto').onclick = () => { selectedSource=null; edit(s => { s.order=[]; s.area_threads=[]; delete s.multicolor; }); };
for (const [id,key] of Object.entries({open:'O',save:'S',undo:'Z',redo:'⇧Z',slice:'Enter',export:'E'})) {
  $(id).title = ($(id).title || $(id).textContent)+' ('+mod+key+')';
}

// Custom zone settings are keyed by the original source index and connected
// component. Changing thread chart IDs or row order preserves that identity.
let panMode=false;
const zoneKey=shape=>shape.source+'/'+shape.region;
// Smoothing changes paths after region detection. It invalidates stitch pins
// through edit(), while keeping zone IDs, exclusions, and palette overrides.
const smoothSliders=all('[data-smoothing]');
for (const input of smoothSliders) {
  let sliding=false, anchor=null;
  input.onpointerdown=()=>{ sliding=true; anchor=null; };
  input.onpointerup=input.onpointercancel=input.onblur=input.onlostpointercapture=()=>{
    sliding=false; anchor=null;
  };
  input.oninput=input.onchange=()=>{
    const value=input.valueAsNumber;
    if (!settings || value===settings.smoothing) return;
    // Keep an entire drag in one undo step. Arrow keys stay independent.
    edit(s=>s.smoothing=value,{merge:sliding && anchor!==null && anchor===history[history.length-1]});
    if (sliding) anchor=history[history.length-1];
  };
}
const paletteChanged=(a,b)=>['colors','background','precise_trace','adaptive_trace'].some(k=>a[k]!==b[k]);
const geometryChanged=(a,b)=>paletteChanged(a,b) || ['width','rotation','mirror','cleanup'].some(k=>a[k]!==b[k]);
const hasFill=mode=>mode==='fill' || mode==='both';
const scalable=style=>hasFill(style.mode) && ['wave','zigzag','scallop','honeycomb','grain','herringbone','steps'].includes(style.pattern);
const styleValue=(style,k)=>k==='scale' ? style.scale ?? 100 : style[k];
const isProfileSetting=k=>k!=='pattern' && k!=='scale';
// A legacy locked recipe includes every field implicitly. When linking it
// back to Setup, avoid introducing a new size lock at the inherited value.
function patternOverrides(values,keys) {
  const inherited=keys.length===zoneFields.length && styleValue(values,'scale')===styleValue(settings,'scale');
  return keys.filter(k=>k==='pattern' || (k==='scale' && !inherited));
}
// Symbolic samples help distinguish motifs at a glance. Preview remains
// the authoritative rendering of the actual stitch paths returned by Rust.
const motifNotes={
  tatami:'Straight, staggered rows',
  wave:'Flowing, curved rows',
  crosshatch:'Open grid at right angles',
  zigzag:'Sharp, repeating peaks',
  scallop:'Rows of rounded arches',
  honeycomb:'Open hexagonal cells',
  diamond:'Lines crossing at ±30°',
  ripple:'Turns from each area’s center',
  grain:'Long, uneven curves',
  herringbone:'Interlaced diagonal ribbons',
  lattice:'Open grid at three angles',
  steps:'Square, stepped rows'
};
function motifArt(style) {
  const pattern=style.pattern;
  const rows=(path,step)=>Array.from({length:Math.ceil(90/step)},(_,i)=>
    '<path transform="translate(0 '+(Math.round(i-45/step)*step)+')" d="'+path+'"/>').join('');
  const repeat=(segment,n=12)=>'M-48 0'+segment.repeat(n);
  const grid=angle=>[angle,-angle].map(a=>'<g transform="rotate('+a+')">'+rows('M-50 0H50',7)+'</g>').join('');
  let paths='';
  switch(pattern) {
    case 'tatami': paths=rows('M-48 0h96M-48 4h96'+
      Array.from({length:9},(_,i)=>'M'+(i*12-48)+' -1v2m6 2v2').join(''),8);break;
    case 'wave': paths=rows(repeat('c6 -7 10 7 16 0',6),5.5);break;
    case 'crosshatch': paths='<g transform="rotate(45)">'+grid(45)+'</g>';break;
    case 'zigzag': paths=rows(repeat('l6 -4 6 4',8),5.5);break;
    case 'scallop': paths=rows(repeat('q7 -10 14 0',7),6);break;
    case 'grain': paths=rows('M-50 1C-18 -9 -19 7 11 0S42 -4 50 0M-50 5C-21 -4 -16 12 12 4S40 1 50 4',9);break;
    case 'herringbone': paths=rows(repeat('l8 -5h-3l8 5h-3',10),8);break;
    case 'lattice': paths=grid(60)+rows('M-50 0H50',7);break;
    case 'steps': paths=rows(repeat('h6v-4h6v4',8),7);break;
    case 'diamond': paths=grid(30);break;
    case 'honeycomb':
      for(let x=-45;x<=45;x+=15) {
        paths+='<g transform="translate('+x+' 0)">'+rows('M-5 0l2.5 -4.33h5L5 0h5M-5 0l2.5 4.33M5 0l-2.5 4.33',8.66)+'</g>';
      }
      break;
    case 'ripple':
      for(let r=3;r<39;r+=5) paths+='<circle r="'+r+'"/><circle cx="'+r+'" r="1.1" stroke="none" fill="#ca5a30"/>';
      break;
  }
  return '<svg viewBox="-32 -11 64 22" fill="none" stroke="currentColor" stroke-width="1.1" stroke-linejoin="round" aria-hidden="true"><g transform="rotate('+Number(style.angle)+')">'+paths+'</g></svg>';
}
function showMotif(style,local) {
  spacingHint(style,local);
  const hint=$(local?'zonePatternHint':'patternHint');
  hint.hidden=!hasFill(style.mode);
  if (hint.hidden) return;
  const key=style.pattern+'-'+style.angle+'-'+!!settings.adaptive_trace;
  if (hint.dataset.motif===key) return;
  hint.dataset.motif=key;
  hint.innerHTML=motifArt(style)+'<span>'+e(motifNotes[style.pattern])+'</span>';
  const ripple=style.pattern==='ripple';
  const repeat=['scallop','honeycomb','herringbone','steps'].includes(style.pattern);
  const spacing=$(local?'zoneSpacingLabel':'spacingLabel');
  const angle=$(local?'zoneAngleLabel':'angleLabel');
  spacing.textContent=ripple?'Ring spacing':'Base spacing';
  spacing.parentElement.title=ripple?'Distance between neighboring rings':'Smaller row spacing makes denser embroidery.';
  angle.textContent=ripple?(settings.adaptive_trace?'Start angle':'Seam angle'):'Fill angle';
  angle.parentElement.title=ripple?'Move the start around the center.':'Rotate the direction of the pattern.';
  $(local?'zoneLength':'length').closest('label').title=repeat?'Stitch length also changes the size of the repeating motif.':'Target length between needle drops.';
  hint.title=scalable(style)?'Adjust Pattern size to resize the repeating motif.':ripple?'Move the start around the center.':'Change the angle to rotate this fill.';
}
const zoneFields=['mode','pattern','spacing','length','angle','underlay','scale'];
const zoneControl=k=>$('zone'+k[0].toUpperCase()+k.slice(1));
const fixedKeys=z=>z ? z.overrides || zoneFields : [];
const patternNames=Object.fromEntries([...$('pattern').options].map(o=>[o.value,o.textContent]));
function syncZoneStyles(s) {
  // Save effective values too, so older readers still render the same design.
  for (const z of s.zones) {
    for (const k of zoneFields) if (!fixedKeys(z).includes(k)) z[k]=s[k];
    // Rust omits the standard size to preserve identities of pre-v4 designs.
    if (z.scale===100) delete z.scale;
  }
}
function spacingHint(style,local) {
  const hint=$(local?'zoneSpacingExplain':'spacingExplain');
  const p=style.pattern, n=style.spacing, length=style.length, f=styleValue(style,'scale')/100;
  const cross=['crosshatch','diamond','lattice'].includes(p);
  const minimum=p==='lattice'?1.6:1;
  const target=({
    crosshatch:Math.max(1,n*2.7), diamond:Math.max(1,n*2.7),
    lattice:Math.max(1.6,4.2*n), grain:n*1.08, zigzag:n*1.35, scallop:n*1.3,
    herringbone:n+1.24*Math.max(.55,Math.min(.49*length,1.6)*f),
    steps:n+1.2*Math.max(.46,Math.min(.52*length,1.8)*f),
    honeycomb:n+Math.sqrt(3)*Math.max(.42,Math.min(.5*length,1.38,.5+1.35*n)*f),
  })[p] ?? n;
  const label=p==='ripple'?'Ring spacing':'Base spacing';
  $(local?'zoneSpacingLabel':'spacingLabel').textContent=label;
  hint.hidden=!hasFill(style.mode);
  hint.textContent=(p==='honeycomb'?'Cell row pitch':p==='ripple'?'Ring target':cross?'Target per pass':'Row target')+
    ' · '+fixed(target,2)+' mm'+(cross?' · '+fixed(minimum,2)+' mm minimum':'')+'. Rows fit the shape.';
}
function extents(items) {
  let a=Infinity,b=Infinity,c=-Infinity,d=-Infinity;
  for (const t of items) if (t.bounds && !t.excluded) {
    const [x,y,u,v]=t.bounds;
    a=Math.min(a,x); b=Math.min(b,y); c=Math.max(c,u); d=Math.max(d,v);
  }
  if (!Number.isFinite(a)) return null;
  const [w,h]=hoops[settings.hoop];
  return {size:dimensions([(c-a)/10,(d-b)/10]),clearance:Math.min(w/2-Math.max(-a,c)/10,h/2-Math.max(-b,d)/10)};
}
function updateDimensions() {
  const extent=slicing?null:extents(traced);
  $('dimensions').textContent='Artwork '+dimensions(size(settings))+' · Stitches '+(slicing?'…':extent?extent.size+' · Edge '+mm(extent.clearance)+' mm':'—');
}
const chosen=new Set();
let groupBy='source', matchingAreas=[], quickSkip=false, originalTrace=false, hoverGroup=null;
function regionGroup(t) { return groupBy==='source'?t.source:t.thread; }
function groupMembers(n) { return traced.filter(t=>!t.excluded && regionGroup(t)===n); }
for(const b of all('[data-group]')) b.onclick=()=>{
  groupBy=b.dataset.group; chosen.clear(); renderZone(); scheduleDraw();
};
let pageIndex=0;
const selectedShapes=()=>traced.filter(t=>chosen.has(zoneKey(t)));
const activeShapes=()=>selectedShapes().filter(t=>!t.excluded);
const bySource=n=>traced.filter(t=>t.source===n && !t.excluded);
const swatch=id=>'<i style="background:'+css(id)+'"></i>';
const fromColor=t=>palette[t.source] || t.thread;
const sourceName=t=>t.background?'Background':thread(fromColor(t));
const sourceSwatch=t=>t.rgb?'<i style="background:rgb('+t.rgb.join(',')+')"></i>':swatch(fromColor(t));
const isMulti=ev=>$('multiPick').checked || ev.ctrlKey || ev.metaKey;
function clearSelection() { chosen.clear(); pageIndex=0; }
function selectAreas(areas,add=false,toggle=false) {
  if (!stableTrace()) { toast('Updating the trace · Try again when ready'); return; }
  const remove=(add || (toggle && areas.length===chosen.size)) && areas.every(t=>chosen.has(zoneKey(t)));
  if (!add) chosen.clear();
  for (const t of areas) {
    if (remove) chosen.delete(zoneKey(t));
    else chosen.add(zoneKey(t));
  }
  quickSkip=false;
  setView('trace');
  renderZone(); scheduleDraw();
  showPicked();
}
function scrollSelection(){
  const panel=$('zonePanel');
  if (panel.hidden || $('zoneSelection').hidden) return;
  panel.scrollTop+=$('zoneSelection').getBoundingClientRect().top-panel.getBoundingClientRect().top;
}
function showPicked(){
  const n=chosen.size, multi=$('multiPick').checked;
  $('chooseZone').textContent=multi&&n?'Edit '+fmt(n)+(n===1?' area':' areas'):'Trace';
  if(!n){ if(!$('zoneList').open)$('zonePanel').scrollTop=0; return; }
  if(!multi){scrollSelection();requestAnimationFrame(scrollSelection);}
}
$('multiPick').onchange=showPicked;
function updateRecipes(action, targets=activeShapes()) {
  if (!targets.length || !stableTrace()) return;
  const before=new Map(settings.zones.map(z=>[zoneKey(z),z]));
  const updated=new Map(before);
  for (const t of targets) {
    const id=zoneKey(t), original=before.get(id);
    const values=Object.fromEntries(zoneFields.map(key=>[key,styleValue(original||settings,key)]));
    const keys=new Set(fixedKeys(original));
    action(values,keys);
    if (!keys.size) updated.delete(id);
    else updated.set(id,{source:t.source,region:t.region,...values,overrides:[...keys]});
  }
  if (updated.size>24000) { toast('Choose fewer areas or increase detail cleanup.'); return; }
  edit(s=>{ s.zones=clone([...updated.values()]); });
}
function applyField(key,value,targets) {
  updateRecipes((v,keys)=>{
    v[key]=value; keys.add(key);
    // Choosing a visible fill on an outline-only area should produce stitches.
    if(key==='pattern' && !hasFill(v.mode)) { v.mode='both'; keys.add('mode'); }
  },targets);
}
function setExcluded(areas,skip,only=false) {
  if (!stableTrace() || !areas.length) return;
  const ids=new Set(areas.map(zoneKey));
  const changes=(only?traced:areas).filter(t=>t.excluded!==(only?!ids.has(zoneKey(t)):skip));
  if (!changes.length) return;
  const changed=new Set(changes.map(zoneKey));
  edit(s=>{
    s.exclude=s.exclude.filter(([a,b])=>!changed.has(a+'/'+b));
    const restored=new Set(s.keep_background);
    for (const t of changes) {
      const hide=only?!ids.has(zoneKey(t)):skip;
      if(t.background) {
        if(hide) restored.delete(t.region); else restored.add(t.region);
      } else if(hide) s.exclude.push([t.source,t.region]);
    }
    s.keep_background=[...restored];
  },{immediate:true});
  if (originalTrace) compareOriginal(false);
  setView('trace');
}
function reflectExclusions() {
  const excluded=new Set(settings.exclude.map(([a,b])=>a+'/'+b));
  const kept=new Set(settings.keep_background);
  for (const t of traced) t.excluded=excluded.has(zoneKey(t)) || (t.background && !kept.has(t.region));
}
function updateHTML(el,html) {
  if (el.dataset.renderKey===html) return;
  // Preserve focus through asynchronous preview refreshes.
  const current=el.contains(document.activeElement)?document.activeElement?.dataset.focus:null;
  el.innerHTML=html; el.dataset.renderKey=html;
  if(current) el.querySelector('[data-focus="'+current+'"]')?.focus({preventScroll:true});
}
function renderGroups() {
  const groups=[];
  const kept=traced.filter(t=>!t.excluded), skipped=traced.length-kept.length;
  const background=traced.filter(t=>t.background);
  $('keptAreas').textContent=fmt(kept.length)+' kept';
  $('skippedAreas').textContent=fmt(skipped)+' skipped';
  $('keptAreas').disabled=!kept.length;
  $('skippedAreas').disabled=!skipped;
  $('edgeAreas').hidden=!background.length;
  $('upgradeTrace').hidden=settings.adaptive_trace || source.demo;
  const assigned=traced.some(t=>t.thread!==fromColor(t)) || new Set(palette).size<palette.length;
  if(!assigned) groupBy='source';
  $('groupChoice').hidden=!assigned;
  for (const b of all('[data-group]')) active(b,b.dataset.group===groupBy);
  $('zoneInstruction').textContent=quickSkip?'Select an area to skip it. Select again to keep it.':
    (skipped?'Dashed areas are skipped. ':'')+(groupBy==='source'?'Choose one shape on the hoop or a color below for all matching areas.':'Select a spool to edit all areas sewn with it.');
  const groupIds=groupBy==='source'?palette.map((id,i)=>i):[...new Set(traced.map(t=>t.thread))];
  for (const source of groupIds) {
    const areas=groupMembers(source);
    if (!areas.length) continue;
    const id=groupBy==='source'?palette[source]:source, n=areas.filter(t=>chosen.has(zoneKey(t))).length;
    const original=groupBy==='source', t=areas[0];
    const name=original?sourceName(t):thread(id);
    const tag=original && !t.background && palette.indexOf(id)!==palette.lastIndexOf(id)?' · '+(source+1):'';
    const label='All '+name+tag+' · '+areas.length+' active '+(areas.length===1?'area':'areas');
    groups.push('<button data-color="'+source+'" data-focus="g'+source+'" aria-label="'+e(label)+'" title="'+e(label)+
      '" aria-pressed="'+(n===areas.length?'true':n?'mixed':'false')+'">'+(original?sourceSwatch(t):swatch(id))+'<span>'+e(name.replace(/ [0-9]+$/,'')+tag)+'</span><b>'+areas.length+'</b></button>');
  }
  updateHTML($('zoneColors'),groups.join('')||'<p>'+(skipped?'Select Skipped, then Keep to bring areas back.':'Check your thread layers or reduce cleanup in Setup.')+'</p>');
}
function renderList(styles) {
  $('regionCount').textContent='('+fmt(traced.length)+')';
  if (!$('zoneList').open) return;
  const words=$('zoneSearch').value.toLowerCase().trim().split(/\s+/);
  const matches=[];
  for(const t of traced) {
    const z=styles.get(zoneKey(t)), style=z||settings;
    const label=(t.background?'Background':thread(t.thread))+' · #'+(t.region+1);
    const note=t.excluded?'Skipped':(hasFill(style.mode)?patternNames[style.pattern]:style.mode)+(z?' · Local':'');
    const desc=t.location+' · '+(t.bounds && !t.excluded ? extents([t]).size:t.traceSize)+' · '+note;
    const text=(label+' '+desc+' '+sourceName(t)+' '+thread(t.thread)).toLowerCase();
    if(words.every(w=>text.includes(w))) matches.push({t,label,desc});
  }
  matchingAreas=matches.map(m=>m.t);
  $('selectMatches').disabled=!matches.length;
  $('selectMatches').textContent='Select all matches · '+fmt(matches.length);
  const batch=16;
  pageIndex=clamp(pageIndex,0,Math.max(0,Math.ceil(matches.length/batch)-1));
  const start=pageIndex*batch, subset=matches.slice(start,start+batch);
  $('regionPrev').disabled=start===0;
  $('regionNext').disabled=start+batch>=matches.length;
  $('regionPage').textContent=matches.length?(start+1)+'–'+(start+subset.length)+' of '+fmt(matches.length):'No matches';
  const markup=subset.map(({t,label,desc})=>{
    const id=zoneKey(t);
    return '<div class="areaRow"><button data-pick="'+id+'" data-focus="p'+id+'" aria-pressed="'+chosen.has(id)+'">'+
      swatch(t.thread)+'<span>'+e(label)+'<small>'+e(desc)+'</small></span></button>'+
      '<button class="text" data-skip="'+id+'" data-focus="s'+id+'" aria-label="'+(t.excluded?'Restore ':'Skip ')+e(label)+'">'+(t.excluded?'Restore':'Skip')+'</button></div>';
  }).join('');
  updateHTML($('areaRows'),markup);
}
function renderZone() {
  if ($('zonePanel').hidden) return;
  const styles=new Map(settings.zones.map(z=>[zoneKey(z),z]));
  const selected=selectedShapes(), targets=selected.filter(t=>!t.excluded), one=selected[0];
  const n=styles.size;
  $('zoneCount').textContent=n+(n===1?' custom zone':' custom zones');
  $('clearZones').disabled=!n;
  $('zoneSelection').hidden=!one;
  $('noShapes').disabled=!one;
  $('allShapes').disabled=!traced.length;
  $('quickSimplify').disabled=$('simplify').disabled=slicing;
  $('zoneSelection').inert=$('zoneColors').inert=$('zoneList').inert=!stableTrace();
  renderGroups(); renderList(styles);
  if (!one) return;
  const singleSource=selected.every(t=>one.source===t.source);
  const label=singleSource ? sourceSwatch(one)+e(sourceName(one))+' · ' :
    selected.every(t=>t.thread===one.thread) ? swatch(one.thread)+e(thread(one.thread))+' · ' : '';
  $('zoneTitle').innerHTML=label+(selected.length===1?'#'+(one.region+1):fmt(selected.length)+' areas');
  const extent=extents(targets);
  $('zoneMeasures').textContent=(slicing?'Updating stitches…':extent?'Stitches '+extent.size+' · '+fmt(targets.reduce((n,t)=>n+t.sewn,0))+' drops':'No stitches')+
    (selected.length!==targets.length?' · '+(selected.length-targets.length)+' skipped':'');
  $('zoneReset').disabled=!targets.some(t=>styles.has(zoneKey(t)));
  $('zoneInputs').hidden=!targets.length;
  active($('restoreZone'),targets.length===selected.length);
  active($('skipZone'),!targets.length);
  $('onlyZone').disabled=targets.length===selected.length && !traced.some(t=>!t.excluded && !chosen.has(zoneKey(t)));
  const uniform=selected.every(t=>t.thread===one.thread);
  $('areaColor').innerHTML=(uniform?spool(one.thread):icon('spool'))+'<strong>'+(uniform?e(thread(one.thread)):'Mixed threads')+'</strong><span>Change color</span>'+icon('right');
  $('areaColor').disabled=!!settings.multicolor;
  const help=settings.multicolor?'Turn off Single thread in Setup to change individual colors.':
    !targets.length?'Skipped areas keep their color. Choose Keep to stitch them.':
    targets.length<selected.length?'Color applies to the whole selection. Patterns apply to kept areas.':'';
  $('areaHelp').textContent=help; $('areaHelp').hidden=!help;
  const border=new Set(settings.outline_areas.map(pair=>pair.join('/')));
  const outlined=targets.filter(t=>border.has(zoneKey(t))).length;
  $('outlineZone').disabled=settings.black_outline || !targets.length;
  $('outlineZone').checked=settings.black_outline || (!!targets.length && outlined===targets.length);
  $('outlineZone').indeterminate=!!outlined && outlined<targets.length;
  $('outlineHelp').hidden=!settings.black_outline && !outlined;
  $('outlineHelp').textContent=settings.black_outline?'Applies to the whole design. Turn it off in Setup to outline only selected areas.':'Black sews last around the outlined areas.';
  const group=bySource(one.source);
  $('sameColor').hidden=!singleSource || group.length<=targets.length;
  $('sameColor').textContent='Select color · '+group.length;
  if(!targets.length) return;
  const originals=targets.map(t=>styles.get(zoneKey(t)));
  const values=originals.map(z=>z||settings);
  const style=values[0];
  const mixed=k=>values.some(v=>styleValue(v,k)!==styleValue(style,k));
  const fill=values.some(v=>hasFill(v.mode));
  all('[data-zone-fill]').forEach(row=>row.hidden=!fill);
  $('patternTiles').hidden=!fill;
  $('zoneScaleRow').hidden=!values.some(scalable);
  showMotif(style,true);
  $('zonePatternHint').hidden=!fill || mixed('pattern') || mixed('mode');
  $('zoneSpacingExplain').hidden=!fill || ['pattern','spacing','length','scale'].some(mixed);
  $('applyLayer').hidden=!singleSource || targets.length!==1 || group.length<2 || !fill;
  $('applyLayer').disabled=$('applyLayer').hidden;
  $('applyLayer').textContent='Copy '+patternNames[style.pattern]+' to all '+group.length+' of this color';
  const lock=originals.every(z=>fixedKeys(z).length===zoneFields.length);
  $('lockRecipe').disabled=lock;
  $('linkProfile').disabled=!originals.some(z=>fixedKeys(z).some(isProfileSetting));
  const keys=zoneFields.filter(k=>originals.some(z=>fixedKeys(z).includes(k)));
  $('inheritance').textContent=lock?'All settings locked.':!keys.length?'All settings follow Setup.':
    !keys.some(isProfileSetting)?'Local pattern · Density and other settings follow Setup.':'Local edits · '+keys.join(', ')+'. Other fields follow Setup.';
  for (const key of zoneFields) {
    const input=zoneControl(key);
    const overrides=originals.some(z=>fixedKeys(z).includes(key));
    const follow=$('inherit-'+key);
    follow.hidden=!overrides || input.closest('label').hidden;
    if(input.type==='checkbox') { input.checked=style[key]; input.indeterminate=mixed(key); }
    else if(input.tagName==='SELECT') { input.value=mixed(key)?'':style[key]; }
    else if(input!==document.activeElement) { input.placeholder=mixed(key)?'Mixed':''; input.value=mixed(key)?'':mm(styleValue(style,key),2); }
  }
  for(const b of all('[data-motif-choice]')) active(b,!mixed('pattern') && b.dataset.motifChoice===style.pattern);
}
$('zonePattern').innerHTML=$('pattern').innerHTML;
$('patternTiles').innerHTML=Object.entries(patternNames).map(([pattern,name])=>
  '<button data-motif-choice="'+pattern+'" title="'+e(motifNotes[pattern])+'">'+motifArt({pattern,angle:0})+e(name)+'</button>').join('');
$('patternTiles').onclick=ev=>{
  const btn=ev.target.closest('[data-motif-choice]');
  if (btn) applyField('pattern',btn.dataset.motifChoice);
};
$('pattern').onchange=ev=>edit(s=>s.pattern=ev.target.value);
$('quickSimplify').onclick=()=>$('simplify').click();
$('profileGuide').onclick=()=>{
  if (!settings || busy()) return;
  const names={auto:'Everyday designs',woven:'Cotton and canvas',light:'Thin, delicate fabrics',
    knit:'Stretchy T-shirts',towel:'Looped surfaces',logo:'Solid shapes and lettering',outline:'Line drawings'};
  const choices=Object.entries(profiles).map(([id,values])=>{
    const title=$('profile').querySelector('[value="'+id+'"]').textContent;
    const hint=id==='outline'?'No fill':fixed(values[1],2)+' mm';
    return '<button data-profile-choice="'+id+'" aria-pressed="'+(id===$('profile').value)+'">'+
      '<i aria-hidden="true" class="fabricSample '+id+'">'+(id==='auto'?icon('needle'):id==='logo'?'A':id==='outline'?icon('star'):'')+'</i>'+
      '<span><b>'+e(title)+'</b> · '+names[id]+'<small>'+values[6]+'</small></span><strong>'+hint+'</strong>'+icon('right')+'</button>';
  }).join('');
  modal('Choose a profile','<p class="choiceNote">Start with the fabric or look you want. Each profile sets stitch density and support. Your chosen fill pattern stays in place.</p><div id="profileChoices">'+choices+'</div>');
  all('[data-profile-choice]').forEach(b=>b.onclick=()=>{
    $('dialog').close();
    $('profile').value=b.dataset.profileChoice;
    $('profile').dispatchEvent(new Event('change'));
  });
};
$('browsePatterns').onclick=()=>{
  if (!settings || busy()) return;
  const choices=Object.entries(patternNames).map(([pattern,name])=>
    '<button data-fill-choice="'+pattern+'" aria-pressed="'+(settings.pattern===pattern)+'">'+
    motifArt({pattern,angle:0})+'<b>'+e(name)+'</b><small>'+e(motifNotes[pattern])+'</small></button>').join('');
  const modeNotice=hasFill(settings.mode)?'Choose a fill for the design. Custom zones keep their own pattern.':
    'Choosing a pattern enables Fill + outline. Your spacing and angle stay the same.';
  modal('Fill patterns','<p class="choiceNote">'+modeNotice+'</p><div id="fillChoices">'+choices+'</div>'+
    '<p class="choiceNote">For a different pattern in one area or color, open Zones and select it there.</p>');
  all('[data-fill-choice]').forEach(b=>b.onclick=()=>{
    $('dialog').close();
    edit(s=>{
      s.pattern=b.dataset.fillChoice;
      if (!hasFill(s.mode)) s.mode='both';
    });
    setView('stitches');
  });
};
function openAreas(){
  if (!settings) return;
  showPanel('zonePanel'); setView('trace'); renderZone(); $('zonePanel').scrollTop=0;
}
$('editZone').onclick=$('reviewTrace').onclick=$('zoneLink').onclick=$('zones').onclick=openAreas;
$('skipAreas').onclick=()=>{
  quickSkip=!quickSkip;
  clearSelection(); setView('trace'); renderZone(); $('zonePanel').scrollTop=0;
  if(quickSkip)toast('Tap to skip or keep · Dashed areas will not sew');
};
$('upgradeTrace').onclick=()=>edit(s=>{s.precise_trace=true; s.adaptive_trace=true;});
// Inspections run on a disposable settings copy. Late replies cannot replace
// the active stitch plan, dirty the project or enable a different candidate.
const inspectBase=1_000_000_000;
let inspectID=inspectBase, inspectionTimer;
function previewAreas(canvas,shapes){
  const c=canvas.getContext('2d');
  const [w,h]=size(settings);
  const scale=Math.min((canvas.width-30)/w,(canvas.height-30)/h);
  c.resetTransform();c.clearRect(0,0,canvas.width,canvas.height);
  c.translate(canvas.width/2-settings.x*scale,canvas.height/2-settings.y*scale);
  c.scale(scale,scale);c.lineWidth=1.5/scale;c.strokeStyle='#1f3a4144';
  for(const t of shapes){
    if(t.excluded)continue;
    const path=t.path || new Path2D();
    if(!t.path)for(const ring of t.paths){
      if(!ring.length)continue;
      path.moveTo(...ring[0]);
      for(let i=1;i<ring.length;i++)path.lineTo(...ring[i]);
      path.closePath();
    }
    c.fillStyle=css(t.thread);c.fill(path,'evenodd');c.stroke(path);
  }
}
function receiveInspection(m){
  if(m.id!==inspectID || !$('dialog').open || !$('simpler'))return;
  const n=m.shapes?.length||0;
  const visible=m.shapes?.filter(t=>!t.excluded).length||0;
  $('afterCount').textContent=m.shapes?threadCount(n,'area'):'Try again';
  $('inspectNote').textContent=m.message || (!visible?'No areas would sew. Try less cleanup.':
    n<traced.length?threadCount(traced.length-n,'fewer area')+' · '+fmt(visible)+' kept':
    n===traced.length?'Same area count. Try stronger cleanup or fewer colors.':threadCount(visible,'kept area'));
  $('applySimple').disabled=!visible || (Number($('reduceDetail').value)===settings.cleanup && Number($('reduceColors').value)===settings.colors);
  previewAreas($('simpler'),m.shapes||[]);
}
$('dialog').addEventListener('close',()=>{clearTimeout(inspectionTimer);inspectID++;});
$('simplify').onclick=()=>{
  if(!settings || slicing || busy())return;
  pause();
  modal('Simplify trace',
    '<div class="simplePair"><div>Current<canvas id="currentTrace" width="460" height="308"></canvas><b id="beforeCount"></b></div>'+
    '<div>Preview<canvas id="simpler" width="460" height="308"></canvas><b id="afterCount"></b></div></div>'+
    '<p role="status" id="inspectNote"></p>'+
    '<label class="reduce">Detail cleanup<output id="reduceValue" for="reduceDetail"></output>'+
    '<input type="range" id="reduceDetail" min="0" max="6" step="0.1"></label>'+
    '<div id="intensity"><button data-clean="0.6">Fine</button><button data-clean="1.5">Balanced</button><button data-clean="3">Bold</button><button data-clean="5">Strong</button></div>'+
    '<label class="reduce">Max colors<output id="colorLimit" for="reduceColors"></output>'+
    '<input type="range" id="reduceColors" min="1" max="12" step="1"></label>'+
    '<p id="simplifyHint"></p><p id="simplifyReset" hidden></p>'+
    '<div class="simpleActions"><button id="leaveSimple" class="button outline">Cancel</button><button class="button primary" id="applySimple" disabled>Apply trace</button></div>'+
    '<div class="selectTiny"><b>Keep your trace</b><p>Select small areas in the current design to review, skip or recolor them together.</p><button class="outline" id="pickSmall"></button></div>');
  $('reduceDetail').value=Math.min(6,Math.max(1.5,settings.cleanup+0.5));
  $('reduceColors').value=settings.colors;
  $('beforeCount').textContent=traced.length?threadCount(traced.length,'area'):'No trace';
  previewAreas($('currentTrace'),traced);
  let tiny=[];
  function inspect(){
    const id=++inspectID;
    clearTimeout(inspectionTimer);
    const cleanup=Number($('reduceDetail').value), colors=Number($('reduceColors').value);
    $('reduceValue').textContent=mm(cleanup)+' mm';
    $('colorLimit').textContent=colors;
    for (const b of all('[data-clean]')) active(b,Number(b.dataset.clean)===cleanup);
    $('simplifyHint').textContent='Merge details smaller than '+mm(cleanup*cleanup,2)+' mm² into their surroundings. Fewer colors can join similar patches.';
    tiny=traced.filter(t=>!t.excluded && !t.background && t.area<cleanup*cleanup);
    $('pickSmall').disabled=!tiny.length;
    $('pickSmall').textContent=tiny.length?'Select '+threadCount(tiny.length,'small area'):'No small areas at this setting';
    $('applySimple').disabled=true;
    const candidate=clone(settings);
    const summary=resetSummary(candidate,colors!==candidate.colors);
    $('simplifyReset').hidden=!summary;
    $('simplifyReset').textContent='Retracing resets '+summary+'. You can undo this.';
    if(colors!==candidate.colors){candidate.order=[];delete candidate.multicolor;}
    if(cleanup!==candidate.cleanup || colors!==candidate.colors){
      candidate.area_threads=[];candidate.keep_background=[];candidate.zones=[];candidate.exclude=[];candidate.outline_areas=[];
      candidate.marks=[];candidate.cleanup=cleanup;candidate.colors=colors;
    }
    $('afterCount').textContent='Tracing…';$('inspectNote').textContent='Checking shapes…';
    inspectionTimer=setTimeout(()=>send('inspect',{id,settings:candidate}),130);
  }
  $('reduceDetail').oninput=$('reduceColors').oninput=inspect;
  for(const b of all('[data-clean]'))b.onclick=()=>{$('reduceDetail').value=b.dataset.clean;inspect();};
  $('pickSmall').onclick=()=>{
    $('dialog').close();
    if ($('zonePanel').hidden) openAreas();
    $('multiPick').checked=false;selectAreas(tiny);
  };
  $('leaveSimple').onclick=()=>$('dialog').close();
  $('applySimple').onclick=()=>{
    const cleanup=Number($('reduceDetail').value), colors=Number($('reduceColors').value);
    $('dialog').close(); compareOriginal(false);
    edit(s=>{s.cleanup=cleanup;s.colors=colors;},{confirmed:true,immediate:true});
  };
  inspect();
};
$('edgeAreas').onclick=()=>selectAreas(traced.filter(t=>t.background));
$('keptAreas').onclick=()=>selectAreas(traced.filter(t=>!t.excluded));
$('skippedAreas').onclick=()=>selectAreas(traced.filter(t=>t.excluded));
$('pickAgain').onclick=()=>{$('zonePanel').scrollTop=0;setView('trace');};
$('clearPick').onclick=()=>{selectAreas([]);$('zonePanel').scrollTop=0;};
$('doneZones').onclick=()=>{showPanel('setup');setView('stitches');};
$('finishZone').onclick=()=>{
  $('doneZones').click();
  document.querySelector('[data-panel="setup"]').focus({preventScroll:true});
};
$('previewZone').onclick=()=>setView('stitches');
$('chooseZone').onclick=()=>{setView('trace');scrollSelection();};
$('zoneGuide').onclick=()=>$('guide').click();
$('applyLayer').onclick=()=>{
  const shape=activeShapes()[0];
  if (shape) applyField('pattern',$('zonePattern').value,bySource(shape.source));
};
$('lockRecipe').onclick=()=>updateRecipes((v,keys)=>zoneFields.forEach(k=>keys.add(k)));
$('linkProfile').onclick=()=>updateRecipes((v,keys)=>{
  const keep=patternOverrides(v,[...keys]);
  keys.clear();keep.forEach(k=>keys.add(k));
});
$('zoneReset').onclick=()=>updateRecipes((v,keys)=>keys.clear());
$('clearZones').onclick=()=>edit(s=>s.zones=[]);
$('restoreZone').onclick=()=>setExcluded(selectedShapes(),false);
$('skipZone').onclick=()=>setExcluded(activeShapes(),true);
$('onlyZone').onclick=()=>setExcluded(selectedShapes(),false,true);
$('allShapes').onclick=()=>selectAreas(traced);
$('noShapes').onclick=()=>selectAreas([]);
$('sameColor').onclick=()=>selectAreas(bySource(selectedShapes()[0].source));
$('zoneColors').onclick=ev=>{
  const button=ev.target.closest('[data-color]');
  hoverGroup=null;
  if (button) selectAreas(groupMembers(Number(button.dataset.color)),isMulti(ev),true);
};
if (desktop) {
  const peek=ev=>{
    const b=ev.target.closest('[data-color]');
    hoverGroup=b && (ev.type==='pointerover' || b.matches(':focus-visible'))?Number(b.dataset.color):null;
    scheduleDraw();
  };
  $('zoneColors').onpointerover=$('zoneColors').onfocusin=peek;
  $('zoneColors').onpointerleave=$('zoneColors').onfocusout=()=>{hoverGroup=null;scheduleDraw();};
}
$('zoneList').ontoggle=()=>{ if (settings) renderZone(); };
$('zoneSearch').oninput=()=>{pageIndex=0; renderZone();};
$('zoneSearch').onkeydown=ev=>{
  if (ev.key==='ArrowDown' || ev.key==='Enter') {
    ev.preventDefault(); $('areaRows').querySelector('[data-pick]')?.focus();
  }
};
$('selectMatches').onclick=ev=>{
  selectAreas(matchingAreas,isMulti(ev));
  $('zoneList').open=false;
};
$('adoptProfile').onclick=()=>{
  const changed=settings.zones.filter(z=>fixedKeys(z).some(isProfileSetting)).length;
  if (!changed) return;
  modal('Use the profile for every pattern?', '<p>Keep all local patterns. Link other settings on '+fmt(changed)+(changed===1?' area':' areas')+
    ' to Setup, including stitch type, spacing, length, angle and underlay. Locked recipes will also change. This can clear pinned pauses.</p>'+
    '<div class="resetActions"><button id="applyProfileAll" class="button primary">Use profile</button><button id="keepRecipes" class="button outline">Cancel</button></div>');
  $('keepRecipes').onclick=()=>$('dialog').close();
  $('applyProfileAll').onclick=()=>{
    $('dialog').close();
    edit(s=>{
      s.zones=s.zones.map(z=>({...z,overrides:patternOverrides(z,fixedKeys(z))})).filter(z=>z.overrides.length);
    });
  };
};
$('regionPrev').onclick=()=>{pageIndex--; renderZone();};
$('regionNext').onclick=()=>{pageIndex++; renderZone();};
$('areaRows').onclick=ev=>{
  const b=ev.target.closest('button');
  if(!b) return;
  const t=traced.find(t=>zoneKey(t)===(b.dataset.pick||b.dataset.skip));
  if(!t) return;
  if (b.dataset.skip) setExcluded([t],!t.excluded);
  else selectAreas([t],isMulti(ev),true);
};
$('areaRows').onkeydown=ev=>{
  const b=ev.target.closest('button');
  if (!b) return;
  const t=traced.find(t=>zoneKey(t)===(b.dataset.pick||b.dataset.skip));
  if (ev.key===' ' && b.dataset.pick && t) {ev.preventDefault(); setExcluded([t],!t.excluded); return;}
  if (!['ArrowDown','ArrowUp'].includes(ev.key)) return;
  ev.preventDefault();
  const buttons=all(b.dataset.pick?'[data-pick]':'[data-skip]');
  buttons[buttons.indexOf(b)+(ev.key==='ArrowDown'?1:-1)]?.focus();
};
$('areaRows').onfocusin=ev=>{
  const b=ev.target.closest('button');
  if (!b) return;
  hoveredShape=traced.find(t=>zoneKey(t)===(b.dataset.pick||b.dataset.skip));
  scheduleDraw();
};
$('areaRows').onfocusout=()=>{hoveredShape=null; scheduleDraw();};
for (const key of zoneFields) {
  const input=zoneControl(key);
  if(input.tagName==='SELECT') {
    const option=new Option('Mixed','');
    option.disabled=true; input.add(option,0);
  }
  const follow=document.createElement('button');
  follow.id='inherit-'+key;
  follow.className='follow text'; follow.hidden=true;
  follow.title='Use '+key+' from Setup'; follow.setAttribute('aria-label',follow.title);
  follow.innerHTML=icon('undo');
  follow.onclick=()=>updateRecipes((v,keys)=>keys.delete(key));
  const row=input.closest('label');
  row.before(follow);
  input.onchange=()=>{
    let value=input.value;
    if (input.type==='checkbox') value=input.checked;
    else if (input.classList.contains('measurement')) {
      const n=readNumber(input);
      if (!Number.isFinite(n)) { input.blur(); renderZone(); dirty(); return; }
      const d=key==='spacing'?100:['angle','scale'].includes(key)?1:10;
      value=Math.round(clamp(n,Number(input.min),Number(input.max))*d)/d;
      input.value=mm(value,2);
    }
    applyField(key,value);
    dirty();
  };
  if (input.classList.contains('measurement')) {
    input.oninput=()=>{ if(!busy()) dirty(true); };
    input.onkeydown=ev=>{
      if (ev.key==='Escape') {ev.preventDefault(); input.value=input.defaultValue; input.blur(); renderZone(); dirty(); }
      if (ev.key==='Enter') input.blur();
    };
  }
}

// Rows retain the source index even after recoloring, merging or reordering.
const spool = id => '<i class="spool" style="--thread:'+css(id)+'"></i>';
const threadCount = (n, label) => fmt(n)+' '+label+(n===1?'':'s');

// The writer can skip an entire enabled layer, even when it has contours.
// Count needle drops before merging or splitting sections, just as Rust does.
function layerRanges(rows) {
  if (!plan && !(traced.length && traced.every(t => t.excluded))) return null;
  const counts = new Map();
  for (const shape of traced) {
    if (shape.sewn) counts.set(shape.layer, (counts.get(shape.layer) || 0) + shape.sewn);
  }
  let end = 0;
  const ranges = rows.map(r => {
    const start = end;
    if (r.enabled) end += counts.get(r.source) || 0;
    return {start, end, source:r.source};
  });
  return end + (counts.get(null)||0) === total || settings.black_outline || settings.outline_areas.length ? ranges : null;
}

function restoreLayerFocus(focus) {
  if (!focus) return;
  const row = $('layers').querySelector('[data-source="'+focus.source+'"]');
  if (!row) return;
  const target = row.querySelector('[data-act="'+focus.act+'"]:not(:disabled)')
    || row.querySelector('[data-act="expand"]:not(:disabled),[data-act="toggle"]');
  target?.focus({preventScroll:true});
  if (row.dataset.index !== focus.index) row.scrollIntoView({block:'nearest'});
}

function renderLayers() {
  const rows = layers();
  const enabled = rows.filter(r => r.enabled);
  const single=!!settings.multicolor || (!settings.area_threads.length && isSingle(rows));
  const locked=rows.length===1 && !settings.area_threads.length && !settings.multicolor;
  $('monoNote').hidden=!settings.multicolor;
  $('single').checked=single || locked;
  $('single').disabled=locked || !enabled.length;
  $('singleChoice').hidden=!(single || locked);
  if (rows.length) $('singleChoice').innerHTML=spool(rows[0].thread)+e(thread(rows[0].thread))+icon('right');
  $('includeAll').disabled=!traced.some(t=>t.excluded) || !stableTrace();
  $('includeAll').textContent='Keep all';
  $('svg').disabled=slicing || !traced.some(shape=>!shape.excluded);
  $('auto').disabled = !settings.order.length && !settings.area_threads.length;
  const ranges = layerRanges(rows);
  const spools = [...new Set(!slicing && plan ? sections.map(s => s.id) : enabled.map(r => r.thread))];
  const changes = sections.filter((s,i) => i && s.id!==sections[i-1].id).length;
  $('sewnColors').hidden=(!settings.area_threads.length || !!settings.multicolor) && !settings.black_outline && !settings.outline_areas.length;
  if(!$('sewnColors').hidden){
    const sequence=sections.map(s=>'<li>'+swatch(s.id)+e(thread(s.id))+'</li>').join('');
    $('sewnColors').innerHTML='<b>Actual sewing order</b><ol>'+sequence+'</ol><p>Area colors stay fixed when a source layer changes. New spools sew last.</p><button id="reviewColors" class="text">Review area colors</button>';
    $('reviewColors').hidden=!settings.area_threads.length || !!settings.multicolor;
    $('sewnColors').querySelector('p').textContent=($('reviewColors').hidden?'':'Area colors stay fixed when a source layer changes. New spools sew last. ')+(settings.black_outline || settings.outline_areas.length?'Black outline sews last.':'');
    $('reviewColors').onclick=()=>{
      const edited=new Set(settings.area_threads.map(zoneKey));
      openAreas(); $('multiPick').checked=false;
      selectAreas(traced.filter(t=>edited.has(zoneKey(t))));
    };
  }
  const layerLabel = threadCount(rows.length,'layer');
  $('layerCount').textContent = layerLabel;
  $('layerCount').title = enabled.length+' of '+rows.length+' enabled';
  $('swatches').innerHTML = spools.length ? spools.map(id => '<i title="'+e(thread(id))+'" style="background:'+css(id)+'"></i>').join('')+icon('right') : '';
  const focusedRow = document.activeElement?.closest('#layers .threadRow');
  const focus = focusedRow && {...focusedRow.dataset, act:document.activeElement.dataset.act};
  let last = null;
  $('layers').innerHTML = rows.map((r, i) => {
    const auto = palette[r.source];
    const range = ranges?.[i];
    const empty = range && range.start === range.end;
    const previous = last;
    if (r.enabled && !empty) last = r;
    const same = previous?.thread === r.thread;
    const pinned = same && range && settings.marks.includes(range.start);
    const expanded = r.enabled && selectedSource === r.source;
    const count = !r.enabled || empty ? 0 : r.stops + (same && r.pause ? 1 : 0);
    const name = traced.some(t=>t.source===r.source && t.background)?'Background':'Layer '+(r.source+1);
    const suffix = !r.enabled ? 'Skipped' : slicing ? '' : empty ? 'Empty' :
      range && same ? (pinned ? 'Pinned' : r.pause ? 'Pause' : 'Joins '+(previous.source+1)) : '';
    const label = name+(suffix ? ' · '+suffix : '');
    const original = auto && auto !== r.thread ? ' · Originally '+e(thread(auto)) : '';
    let note;
    if (empty) note = '<p>No stitches in this layer. Restore areas in Trace or adjust cleanup. Its pauses are inactive.</p>';
    else if (pinned) note = '<p>A pin at stitch '+fmt(range.start)+' already stops before this layer. Choose Unpin there to remove it.</p>';
    else if (same) note = '<label class="row check">Stop before this layer<input type="checkbox" data-act="pause" '+(r.pause ? 'checked' : '')+'></label>'+
      (range && !slicing ? '<p>'+(r.pause ? 'Pause after layer '+(previous.source+1)+' and keep the same spool.' : 'Sews with layer '+(previous.source+1)+' without a stop.')+'</p>' : '');
    else note = '<p>'+(slicing ? 'Checking stops…' : !range ? 'Slice to check stops.' : !previous ? 'The first sewn layer starts immediately.' : 'The thread change adds a stop automatically.')+'</p>';
    return '<div class="threadRow'+(r.enabled?'':' off')+'" data-index="'+i+'" data-source="'+r.source+'" role="group" aria-label="'+label+', position '+(i+1)+' of '+rows.length+'"><div class="layer">'+
      '<span class="handle" data-act="drag" title="Drag to reorder">'+icon('drag')+'</span>'+
      '<button class="change" data-act="change" title="Change '+e(thread(r.thread))+' · '+name+original+'">'+spool(r.thread)+
      '<span class="layerName"><strong>'+e(thread(r.thread))+'</strong><small>'+label+'</small></span></button>'+
      '<button class="pauseEdit" data-act="expand" title="Configure stops for this layer" aria-label="Configure stops for layer '+(r.source+1)+'" aria-expanded="'+expanded+'" aria-controls="layerStops'+r.source+'" '+(!r.enabled?'disabled':'')+'>'+icon('pause')+(count ? '<b class="pauseMarker">'+count+'</b>' : '')+'</button>'+
      '<button data-act="toggle" title="'+(r.enabled?'Skip this layer':'Enable this layer')+'">'+icon(r.enabled?'eye':'hide')+'</button>'+
      '<div class="order"><button data-act="up" title="Move up" aria-disabled="'+(i===0)+'">'+icon('up')+'</button>'+
      '<button data-act="down" title="Move down" aria-disabled="'+(i===rows.length-1)+'">'+icon('down')+'</button></div></div>'+
      '<div id="layerStops'+r.source+'"'+(expanded ? ' class="pauseBox">' + (empty ? '' : '<div class="row">Extra pauses<div class="stepper">'+
        '<button data-act="less" title="Remove a pause" aria-disabled="'+(!r.stops)+'">'+icon('minus')+'</button><b>'+r.stops+'</b>'+
        '<button data-act="more" title="Add a pause" aria-disabled="'+(r.stops>=3)+'">'+icon('plus')+'</button></div></div>')+note : ' hidden>')+'</div></div>';
  }).join('') || '<p>'+(slicing ? 'Finding colors…' : 'Adjust the setup to generate a thread sequence.')+'</p>';
  restoreLayerFocus(focus);
  const n = Math.max(0, sections.length-1);
  $('sequenceSummary').innerHTML = '<div>'+ (slicing ? 'Updating sequence…' : plan ?
    '<strong>'+layerLabel+' · '+threadCount(spools.length,'spool')+' · '+threadCount(changes,'change')+'</strong><br>'+
    sections.length+' / 12 sections · '+threadCount(n,'stop') : 'No stitch plan yet')+
    (settings.marks.length ? '<div class="markList">'+settings.marks.map(m => '<button data-mark="'+m+'" title="Jump to pinned pause">'+icon('pin')+fmt(m)+'</button>').join('')+'<button id="clearPins">Clear pins</button></div>' : '')+'</div>';
  if ($('clearPins')) $('clearPins').onclick = () => edit(s => s.marks = [], {at:position, immediate:true});
  all('[data-mark]').forEach(b => b.onclick = () => seek(Number(b.dataset.mark)));
}
function changeRows(fn, preservePins=false) {
  edit(s => {
    s.order = clone(layers());
    fn(s.order);
    if (s.multicolor && s.order.length>1 && !isSingle(s.order)) delete s.multicolor;
  },{keepMarks:preservePins && !!settings.multicolor,threadEdit:true});
}
function moveLayer(i, j) {
  if (i !== j && j >= 0 && j < layers().length)
    changeRows(rows => rows.splice(j, 0, rows.splice(i, 1)[0]));
}
function assignAreas(areas,id) {
  if (!areas.length || !stableTrace() || settings.multicolor) return;
  const original=new Map(layers().map(r=>[r.source,r.thread]));
  edit(s=>{
    const assignments=new Map(s.area_threads.map(a=>[zoneKey(a),a]));
    for (const {source,region} of areas) {
      const key=zoneKey({source,region});
      if(id===null || original.get(source)===id) assignments.delete(key);
      else assignments.set(key,{source,region,thread:id});
    }
    s.area_threads=[...assignments.values()];
  },{immediate:true});
  compareOriginal(false);setView('trace');
}
$('areaColor').onclick=()=>chooseColor(null,false,selectedShapes());
function chooseColor(i, changeAll=false,areas=null) {
  if (areas && (!areas.length || !stableTrace() || settings.multicolor))return;
  const current = areas ? (areas.every(t=>t.thread===areas[0].thread)?areas[0].thread:null) : layers()[i].thread;
  const available=[...new Set(traced.filter(t=>!t.excluded).map(t=>t.thread))];
  const local=areas?'<div class="colorContext"><div class="heading"><b>In this design</b><button class="text" id="followColor">Use layer color</button></div><div class="recentColors">'+
    available.map(id=>'<button data-palette="'+id+'" aria-pressed="'+(current===id)+'" aria-label="'+e(thread(id))+'" title="'+e(thread(id))+'">'+spool(id)+'</button>').join('')+'</div></div>':'';
  modal(areas?'Thread for '+threadCount(areas.length,'area'):'Janome thread chart',local+'<input type="search" id="search" autocomplete="off" placeholder="Search by name or number" aria-label="Search thread chart"><div id="chart"></div>');
  const render = () => {
    const q = $('search').value.trim().toLowerCase();
    $('chart').innerHTML = [...chart.values()].filter(t => t.name.toLowerCase().includes(q)).map(t =>
      '<button aria-pressed="'+(current===t.id)+'" data-thread="'+t.id+'">'+spool(t.id)+
      '<span class="chartName"><strong>'+e(t.name)+'</strong></span>'+(current===t.id?icon('check'):'')+'</button>'
    ).join('') || '<p>No matching threads.</p>';
  };
  render();
  $('search').oninput = render;
  if(areas){
    $('followColor').onclick=()=>{$('dialog').close();assignAreas(areas,null);};
    for(const b of all('[data-palette]'))b.onclick=()=>{$('dialog').close();assignAreas(areas,Number(b.dataset.palette));};
  } else $('search').focus();
  $('chart').onclick = ev => {
    const b = ev.target.closest('[data-thread]');
    if (!b) return;
    $('dialog').close();
    if(areas){assignAreas(areas,Number(b.dataset.thread));return;}
    const rethread=rows => {
      if (changeAll || settings.multicolor) rows.forEach(row=>row.thread=Number(b.dataset.thread));
      else rows[i].thread=Number(b.dataset.thread);
    };
    changeRows(rethread,true);
    setView('stitches');
  };
}
$('layers').onclick = ev => {
  const button = ev.target.closest('[data-act]');
  if (!button || button.getAttribute('aria-disabled')==='true') return;
  const i = Number(button.closest('[data-index]').dataset.index);
  const rows = layers(), r = rows[i];
  switch (button.dataset.act) {
    case 'change': chooseColor(i); break;
    case 'up': moveLayer(i,i-1); break;
    case 'down': moveLayer(i,i+1); break;
    case 'toggle':
      if (r.enabled && rows.filter(x => x.enabled).length===1) toast('Keep at least one layer enabled.');
      else changeRows(rows => rows[i].enabled = !r.enabled);
      break;
    case 'expand':
      selectedSource = selectedSource === r.source ? null : r.source;
      renderLayers();
      $('layers').children[i].scrollIntoView({block:'nearest'});
      break;
    case 'pause': changeRows(rows => rows[i].pause = button.checked); break;
    case 'more': changeRows(rows => rows[i].stops++); break;
    case 'less': changeRows(rows => rows[i].stops--); break;
  }
};
let dragRow;
$('layers').onpointerdown = ev => {
  const handle = ev.target.closest('.handle');
  if (!handle || ev.button !== 0) return;
  const row = handle.closest('.threadRow');
  dragRow = {i:Number(row.dataset.index), destination:null};
  row.classList.add('dragging');
  $('layers').setPointerCapture(ev.pointerId);
};
$('layers').onpointermove = ev => {
  if (!dragRow) return;
  const rows = all('.threadRow');
  let dest = rows.length;
  rows.forEach((row,i) => {
    row.classList.remove('dropBefore','dropAfter');
    const r = row.getBoundingClientRect();
    if (ev.clientY < (r.top+r.bottom)/2 && dest===rows.length) dest=i;
  });
  const panel = $('sequence').getBoundingClientRect();
  if (ev.clientY < panel.top + 19) $('sequence').scrollTop -= 12;
  if (ev.clientY > panel.bottom - 19) $('sequence').scrollTop += 12;
  if (rows[dest]) rows[dest].classList.add('dropBefore');
  else rows[rows.length-1].classList.add('dropAfter');
  dragRow.destination = dest > dragRow.i ? dest-1 : dest;
};
$('layers').onpointerup = () => {
  if (dragRow && dragRow.destination !== null) moveLayer(dragRow.i, dragRow.destination);
  if (dragRow) renderLayers();
  dragRow = null;
};
$('layers').onpointercancel = () => { dragRow = null; renderLayers(); };

// A block boundary is a machine stop. The playhead counts needle drops,
// including underlay, while all jump movements are kept out of the index.
let metres = 0;
function buildPaths() {
  sections = []; total = metres = 0;
  let x = 0, y = 0;
  for (const block of plan?.blocks || []) {
    const start = total, points = [], path = new Path2D(), travel = [];
    path.moveTo(x,y);
    for (const st of block.stitches) {
      const px=st.x/10, py=st.y/10;
      if (st.jump) {
        path.moveTo(px,py);
        travel.push({after:total,x,y,px,py});
      } else {
        path.lineTo(px,py);
        metres += Math.hypot(px-x, py-y) / 1000;
        points.push({x,y,px,py});
        total++;
      }
      x=px; y=py;
    }
    sections.push({id:block.thread, start, end:total, path, points, travel});
  }
}
function updateStats() {
  const colors = new Set(sections.map(s => s.id)).size;
  const stops = Math.max(0, sections.length-1);
  const warnings = plan?.warnings || [];
  const ok = !slicing && total > 0 && !invalid;
  $('export').disabled = !ok || !!drag;
  $('showSheet').disabled = $('openSheet').disabled = $('tryFabric').disabled = !total || slicing || !!drag;
  $('slice').disabled = slicing;
  $('stitches').textContent = fmt(total);
  $('threads').textContent = colors;
  $('stops').textContent = stops;
  $('threadLabel').textContent = colors===1?'spool':'spools';
  $('stopLabel').textContent = stops===1?'stop':'stops';
  $('metres').textContent = fixed(metres,1);
  $('track').innerHTML = sections.map(s => '<i style="flex:'+ (s.end-s.start) +';background:'+css(s.id)+'"></i>').join('');
  $('seek').max = Math.max(total,1);
  $('pins').innerHTML = total ? settings.marks.map(m => '<i style="left:'+(100*m/total)+'%"></i>').join('') : '';
  for (const id of ['seek','goToStitch','play','previous','next']) $(id).disabled = !total || slicing;
  $('pinCount').textContent = fmt(settings.marks.length)+' pinned';
  $('status').className = invalid?'error':warnings.length?'warning':'';
  const label = slicing ? 'Slicing…' : invalid ? 'Check design' : warnings.length ? 'Review notes' : 'Ready to export';
  $('status').innerHTML = icon(slicing?'layers':(invalid || warnings.length)?'warning':'good')+'<span>'+label+'</span>';
  $('issue').hidden = !invalid;
  $('issue').innerHTML = icon('warning')+'<span>'+e(invalid)+'</span>'+icon('right');
  $('issue').title = invalid;
  updatePreviewTools();
  updatePlayhead();
}
// A position counts completed stitches. At a stop, the section on the right
// is about to start, while the section on the left supplied the last stitch.
function playheadDetails(point, editing=false) {
  const section = sections.find(s => s.end >= point);
  const next = sections.find(s => s.start === point);
  const remove = settings.marks.includes(point);
  const boundary = point>0 && next;
  let info;
  if (slicing) info = 'Updating stitch plan…';
  else if (!total) info = 'No stitches to preview.';
  else if (point===null) info = 'Enter a whole number from 0 to '+fmt(total)+'.';
  else if (point===0) info = 'Load first '+thread(next.id)+' · Play to preview the stitch order.';
  else if (point===total) info = desktop?'Full design · Choose a stitch on the timeline to add a pause.':'Full design · Select a stitch for an extra pause.';
  else if (boundary) {
    const finished = 'Finished '+thread(section.id);
    info = section.id===next.id
      ? finished+(remove?' · Pinned pause':' · Pause')+' · Keep this spool'
      : 'Stop · '+finished+' · Load next '+thread(next.id);
  } else {
    info = editing ? 'Press Enter to go to stitch '+fmt(point)+'.' : 'Sewing '+thread(section.id);
    if (sections.length>=12) info += ' · Another pin would exceed 12 sections.';
    else if (!editing) info += (section.end===total?' · Ends at ':' · Next stop at ')+fmt(section.end);
  }
  const detail = $('playheadInfo');
  if (detail.textContent!==info) detail.textContent=info;
  const mark = $('mark');
  mark.disabled = slicing || !total || point===null || (!remove && (point<=0 || point>=total || !!boundary || settings.marks.length>=64));
  mark.title = remove ? 'Remove this pause (P)' : boundary ? 'A stop already exists here' :
    mark.disabled ? info : 'Add a stop after stitch '+fmt(point)+' (P)';
  if (mark.getAttribute('aria-pressed') !== String(remove)) {
    mark.innerHTML = icon('pin')+(remove?'Unpin':'Pause here');
    mark.setAttribute('aria-pressed',String(remove));
  }
  return info;
}
const goToStitch = $('goToStitch');
function syncPartialPreview() {
  const part=view==='stitches' && !!total && position<total && !slicing;
  const btn=$('wholePreview');
  if (btn.hidden===part) {
    $('stitchTotal').hidden=part;
    btn.hidden=!part;
  }
  if (part) {
    const percent=Math.max(0,Math.floor(position/total*100))+'%';
    if ($('visiblePercent').textContent!==percent) $('visiblePercent').textContent=percent;
    btn.title=fmt(position)+' of '+fmt(total)+' stitches shown. Export includes every stitch.';
    btn.setAttribute('aria-label','Show the full design. '+btn.title);
  }
  const action=$('export');
  const label=invalid || (slicing ? 'Waiting for preview…' : part ? 'Export the entire design · '+fmt(total)+' stitches' : 'Export JEF ('+mod+'E)');
  if(action.title!==label)action.title=label;
}
$('wholePreview').onclick=()=>{seek(total);$('play').focus({preventScroll:true});};
function updatePlayhead() {
  syncPartialPreview();
  highlightStep();
  $('seek').value = position;
  $('position').textContent = fmt(position);
  $('total').textContent = fmt(total);
  goToStitch.value = position;
  goToStitch.removeAttribute('aria-invalid');
  const info = playheadDetails(position);
  const label = fmt(position)+' / '+fmt(total)+' · '+info;
  $('seek').title = label;
  $('seek').setAttribute('aria-valuetext',label);
}
// Accept plain digits and the same grouped form used in the readout.
function enteredStitch() {
  const raw = goToStitch.value.trim();
  const digits = raw.replace(/[^0-9]/g,'');
  const n = Number(digits);
  return digits && n<=total && (raw===digits || raw===fmt(n)) ? n : null;
}
goToStitch.onfocus = () => { pause(); goToStitch.select(); };
goToStitch.onmousedown = ev => {
  if (ev.button===0 && document.activeElement!==goToStitch) {
    ev.preventDefault();
    goToStitch.focus();
  }
};
goToStitch.oninput = () => {
  const n = enteredStitch();
  goToStitch.setAttribute('aria-invalid',String(n===null));
  playheadDetails(n,true);
};
goToStitch.onkeydown = ev => {
  if (ev.ctrlKey || ev.metaKey || ev.isComposing) return;
  if (ev.key==='Escape') {
    ev.preventDefault();
    updatePlayhead();
    goToStitch.blur();
  } else if (ev.key==='Enter') {
    ev.preventDefault();
    if (enteredStitch()===null) goToStitch.select();
    else goToStitch.blur();
  }
};
goToStitch.onblur = () => {
  if (slicing || !total || goToStitch.disabled) return;
  const n = enteredStitch();
  if (n===null) toast('Enter a whole stitch number from 0 to '+fmt(total)+'.');
  if (n!==null && n!==position) seek(n);
  else updatePlayhead();
};
function seek(point) {
  pause();
  setView('stitches');
  position = clamp(Math.round(point),0,total);
  updatePlayhead();
  scheduleDraw();
}
function pause() {
  if (!playing) return;
  playing=false;
  cancelAnimationFrame(tickId);
  $('play').innerHTML=icon('play');
  $('play').title='Play stitches (Space)';
}
function play() {
  if (playing) { pause(); return; }
  if (!total || slicing) return;
  setView('stitches');
  if (position === total) position = 0;
  let time=performance.now(), progress=position;
  playing = true;
  $('play').innerHTML=icon('pause');
  $('play').title='Pause (Space)';
  function tick(now) {
    if (!playing) return;
    progress += Math.max(0,now-time)/1000 * Number($('speed').value);
    time=now;
    position=Math.min(total,Math.floor(progress));
    updatePlayhead();
    scheduleDraw();
    if (position === total) pause();
    else tickId=requestAnimationFrame(tick);
  }
  tickId=requestAnimationFrame(tick);
}
$('mark').onclick = () => {
  if ($('mark').disabled) return;
  pause();
  edit(s => {
    if (s.marks.includes(position)) s.marks=s.marks.filter(m => m!==position);
    else s.marks=[...s.marks,position].sort((a,b) => a-b);
  }, {keepMarks:true,at:position,immediate:true});
};
$('play').onclick = play;
$('seek').oninput = ev => seek(Number(ev.target.value));
$('previous').onclick = () => seek([...sections].reverse().find(s => s.start < position)?.start || 0);
$('next').onclick = () => seek(sections.find(s => s.end > position)?.end || total);
// Read the actual machine sections, including pins, recolored areas and the
// finishing outline. They need not correspond one-to-one with source layers.
function showSheet(checks=false) {
  if (!settings || slicing || busy() || drag || dragRow) return;
  pause();
  const generation=lastRequest;
  let body=invalid ? '<p class="sheetAlert"><b>Export blocked</b> · '+e(invalid)+'</p>' :
    checks ? '<p class="sheetReady">'+icon('good')+'File checks passed. Check placement and test on a scrap of your fabric.</p>' : '';
  for (const msg of plan?.warnings || []) body+='<p class="sheetAlert">'+e(msg)+'</p>';
  if (sections.length) {
    const changes=sections.filter((s,i)=>i && s.id!==sections[i-1].id).length;
    const pauses=sections.length-1-changes;
    const jumps=sections.reduce((n,s)=>n+s.travel.length,0);
    const ranges=layerRanges(layers()) || [];
    const metrics=[fmt(total)+(total===1?' stitch':' stitches'),threadCount(new Set(sections.map(s=>s.id)).size,'spool'),threadCount(sections.length-1,'stop'),threadCount(jumps,'jump')];
    body+='<div class="sheetSummary"><strong>'+e($('filename').textContent)+'</strong><span>Hoop '+e(settings.hoop)+' · '+dimensions(hoops[settings.hoop])+'</span>'+
      '<div>'+metrics.map(v=>'<span>'+v+'</span>').join('')+'</div></div>'+
      '<h3>Sewing order</h3><p class="sheetHint">Select a row to pause just before that section. Press Play to watch it sew.</p><div class="sheetSections">';
    sections.forEach((s,i)=>{
      const ids=ranges.filter(r=>r.start<r.end && r.end>s.start && r.start<s.end).map(r=>r.source+1);
      const same=i>0 && sections[i-1].id===s.id;
      const action=!i?'Load first':same?'Pause · Keep this spool':'Change thread';
      const layers=ids.length ? ' · '+(ids.length===1?'Layer ':'Layers ')+ids.join(', ') : '';
      body+='<button class="planRow" data-seek="'+s.start+'" title="Pause before stitch '+fmt(s.start+1)+'"><span class="stepNumber">'+(i+1)+'</span>'+spool(s.id)+
        '<span><b>'+e(thread(s.id))+'</b><small'+(same?' class="sameSpool"':'')+'>'+action+layers+'</small></span>'+
        '<span class="stepRange">'+fmt(s.end-s.start)+'<small>'+fmt(s.start+1)+'–'+fmt(s.end)+'</small></span>'+icon('right')+'</button>';
    });
    body+='</div><p class="sheetHint">'+threadCount(changes,'thread change')+' · '+threadCount(pauses,'same-thread pause')+'</p>';
    if (pauses) body+='<p class="sheetAlert">Same-thread pauses are experimental. A placeholder color may appear. Keep the current spool and test on scraps.</p>';
    if (desktop && !invalid) body+='<div class="sheetSave"><span>Open the saved HTML in a browser to print.</span><button class="primary" id="saveSheet">'+icon('download')+'Save run sheet</button></div>';
  }
  modal(checks?'Design checks':'Thread run sheet',body);
  all('[data-seek]').forEach(b=>b.onclick=()=>{
    $('dialog').close();
    if (generation===lastRequest && !slicing) seek(Number(b.dataset.seek));
  });
  if ($('saveSheet')) $('saveSheet').onclick=()=>{
    $('dialog').close();
    if (generation===lastRequest && !slicing && !invalid && !busy()) fileAction('sheet');
  };
}
$('showSheet').onclick=$('openSheet').onclick=()=>showSheet();
$('status').onclick=$('issue').onclick=()=>showSheet(true);

// All preview geometry uses millimeters relative to the center of the hoop.
// The preview works in CSS pixels and only scales for device pixels at paint time.
const canvas = $('canvas'), ctx = canvas.getContext('2d');
let frame = 0, drag = null, hover = false, hoveredShape = null, traced = [];
// Fabric is an editor-only proofing surface. Its state never enters a project,
// the Rust settings, a retrace, the undo stack or the machine file.
const canvasSurface={kind:'cotton',color:'#fbfaf4'};
let rememberCanvas=false, canvasDraft=null;
function applySurface(value) {
  Object.assign(canvasSurface,value);
  document.documentElement.style.setProperty('--fabric-color',value.color);
  const title=fabricTypes[value.kind]+' · '+value.color.toUpperCase()+' · Canvas fabric and color';
  $('canvasFabric').title=title;
  if($('canvasPhone'))$('canvasPhone').title=title;
}
function proofSurface() {
  return canvasDraft && $('dialog').open && $('surfacePreview') ? canvasDraft : canvasSurface;
}
const fabricTypes={plain:'Plain',cotton:'Cotton',linen:'Linen',denim:'Denim',knit:'Knit',towel:'Toweling'};
const canvasPalette={
  Ivory:'#fbfaf4',White:'#ffffff',Flax:'#dec9a7',Sand:'#b4926b',Rose:'#efb7b0',Coral:'#c6604b',
  Sage:'#9eaf93',Pine:'#315848',Sky:'#a4c7d2',Indigo:'#345278',Navy:'#202e44',Charcoal:'#212325'
};
const rgbFromHex=hex=>[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16));
function darkColor(rgb) {
  const [r,g,b]=rgb.map(n=>n<11?n/3294.6:((n/255+.055)/1.055)**2.4);
  return .2126*r+.7152*g+.0722*b<.18;
}
// Derive one seamless height texture per material. Shade in the selected color,
// keeping both shadows on white cloth and raised strands on very dark cloth.
const fabricRelief=new Map(), fabricTiles=new Map();
const tileSide=192;
function makeRelief(kind) {
  if (fabricRelief.has(kind)) return fabricRelief.get(kind);
  const relief=new Float32Array(tileSide*tileSide);
  const tau=Math.PI*2;
  for (let y=0,i=0;y<tileSide;y++) for (let x=0;x<tileSide;x++,i++) {
    const u=x/tileSide,v=y/tileSide;
    const grain=Math.sin(x*3721+y*4537+x*y*3);
    let lift=0;
    if (kind==='cotton' || kind==='linen') {
      const rough=kind==='linen', n=rough?18:32;
      const a=u*n+(rough?.08*Math.sin(tau*(2*v+3*u)):0);
      const b=v*n+(rough?.1*Math.cos(tau*(4*u+v)):0);
      const weft=(Math.cos(Math.PI*(a-.5))*Math.cos(Math.PI*(b-.5))+1)/2;
      const warp=-Math.cos(tau*a)*(1-weft)-Math.cos(tau*b)*weft;
      lift=warp*(rough?.13:.075)+grain*.022+(rough?.034*Math.sin(tau*(a+v)):0);
    } else if (kind==='denim') {
      lift=.105*Math.sin(tau*(18*u+12*v))+.05*Math.sin(tau*36*u)+.04*grain;
    } else if (kind==='knit') {
      const rib=Math.abs((u*10)%1-.5);
      lift=-.11*Math.cos(tau*10*u)-.08*Math.sin(tau*(10*v+rib*1.6))+.025*grain;
    } else if (kind==='towel') {
      const a=(u*12+.23*Math.sin(tau*5*v))%1;
      const b=(v*12+.26*Math.cos(tau*7*u))%1;
      const radius=Math.hypot((a+1)%1-.5,(b+1)%1-.5);
      lift=.13*Math.sin(radius*16)+.07*grain;
    }
    relief[i]=lift;
  }
  fabricRelief.set(kind,relief);
  return relief;
}
function fabricTile(kind,color) {
  const cached=fabricTiles.get(kind);
  if (cached?.color===color) return cached;
  const tile=document.createElement('canvas');
  tile.width=tile.height=tileSide;
  const c=tile.getContext('2d'), pixels=c.createImageData(tileSide,tileSide);
  const relief=makeRelief(kind), base=rgbFromHex(color);
  for(let i=0;i<relief.length;i++) {
    const d=relief[i];
    for(let k=0;k<3;k++)pixels.data[4*i+k]=base[k]+d*(d>0?255-base[k]:base[k]);
    pixels.data[4*i+3]=255;
  }
  c.putImageData(pixels,0,0);
  // Prefilter at low zoom so repeating threads don't alias as the hoop moves.
  const levels=[tile];
  for(let width=tileSide/2;width>=24;width/=2) {
    const small=document.createElement('canvas');
    small.width=small.height=width;
    small.getContext('2d').drawImage(levels[levels.length-1],0,0,width,width);
    levels.push(small);
  }
  const entry={color,levels};
  fabricTiles.set(kind,entry);
  return entry;
}
function layFabric(c,{color,kind},x,y,w,h,scale) {
  c.save();
  c.fillStyle=color;
  c.fillRect(x,y,w,h);
  if (kind!=='plain') {
    const {levels}=fabricTile(kind,color);
    const density=12*scale*Math.abs(c.getTransform().a);
    const tile=levels.find(t=>t.width<=density*1.65) || levels[levels.length-1];
    const factor=12*scale/tile.width;
    const pattern=c.createPattern(tile,'repeat');
    if (pattern) {
      c.scale(factor,factor);
      c.fillStyle=pattern;
      c.globalAlpha=clamp(density/22,.15,1);
      c.fillRect(x/factor,y/factor,w/factor,h/factor);
    }
  }
  c.restore();
}
// Compare nearby colors in Oklab. The hint is advisory. Thread sheen, the
// density of a fill and the lighting can change the visible contrast.
function threadLab(rgb) {
  const [r,g,b]=rgb.map(n=>n<11?n/3294.6:((n/255+.055)/1.055)**2.4);
  const l=Math.cbrt(.41222*r+.53633*g+.05145*b);
  const m=Math.cbrt(.21190*r+.68070*g+.10740*b);
  const s=Math.cbrt(.08830*r+.28172*g+.62998*b);
  return [.21045*l+.79362*m-.00407*s,1.978*l-2.42859*m+.45059*s,.0259*l+.78277*m-.80867*s];
}
function chooseCanvas() {
  if (!settings || busy() || drag || dragRow) return;
  pause();
  const dialog=$('dialog');
  const draft={...canvasSurface};
  canvasDraft=draft;
  dialog.classList.add('canvasChooser');
  dialog.addEventListener('close',()=>{
    if (canvasDraft!==draft) return;
    canvasDraft=null;
    dialog.classList.remove('canvasChooser');
    scheduleDraw();
  },{once:true});
  const matched=({auto:'cotton',woven:'cotton',light:'linen',knit:'knit',towel:'towel'})[$('profile').value];
  const colors=Object.entries(canvasPalette).map(([name,value])=>'<button data-canvas-color="'+value+'" title="'+name+'" aria-label="'+name+'" style="background:'+value+';color:'+(darkColor(rgbFromHex(value))?'#fff':'#10261e')+'">'+icon('check')+'</button>').join('');
  const types=Object.entries(fabricTypes).map(([id,name])=>'<button data-material="'+id+'"><canvas width="250" height="76" aria-hidden="true"></canvas>'+name+'</button>').join('');
  const channels=['Red','Green','Blue'].map((name,i)=>'<label>'+name+'<input type="range" min="0" max="255" step="1" data-rgb="'+i+'"><output></output></label>').join('');
  modal('Canvas fabric',
    '<p class="choiceNote">Preview only. Your profile and stitches stay the same.</p>'+
    '<div class="surfacePreview"><canvas id="surfacePreview" width="912" height="196" aria-label="Design and threads on this fabric"></canvas></div><div id="canvasCaption" role="status"></div>'+
    '<div class="surfaceTitle"><h3>Texture</h3>'+(matched?'<button id="matchProfile" class="text">Match profile · '+fabricTypes[matched]+'</button>':'')+'</div>'+
    '<div id="fabricChoices">'+types+'</div>'+
    '<div class="surfaceTitle"><h3>Color</h3><label>Hex <input id="canvasHex" inputmode="text" autocomplete="off" spellcheck="false" maxlength="7" aria-describedby="canvasHexHint"></label></div>'+
    '<div id="canvasColors">'+colors+'</div>'+
    '<p role="status" id="canvasHexHint" hidden>Enter a six-digit color, such as #345278.</p>'+
    '<details id="mixCanvas"><summary>Mix a custom color</summary>'+channels+'</details>'+
    '<div class="surfaceActions"><button id="defaultCanvas" class="text">Reset</button><button id="cancelCanvas" class="outline">Cancel</button><button id="applyCanvas" class="primary">Apply to canvas</button></div>');
  const hex=$('canvasHex'), inputs=all('[data-rgb]');
  // A cached miniature keeps the RGB sliders responsive on long stitch plans.
  const mini=document.createElement('canvas');
  mini.width=300; mini.height=196;
  const threads=[...new Set(sections.map(s=>s.id))];
  if (total) {
    let x0=Infinity,y0=Infinity,x1=-Infinity,y1=-Infinity;
    for(const section of sections) for(const {x,y,px,py} of section.points) {
      x0=Math.min(x0,x,px); y0=Math.min(y0,y,py);
      x1=Math.max(x1,x,px); y1=Math.max(y1,y,py);
    }
    const c=mini.getContext('2d');
    const k=Math.min(260/Math.max(1,x1-x0),162/Math.max(1,y1-y0));
    c.translate(150,98); c.scale(k,k); c.translate(-(x0+x1)/2,-(y0+y1)/2);
    c.lineCap=c.lineJoin='round';
    c.lineWidth=Math.max(.4,1.35/k);
    for(const section of sections) {
      c.strokeStyle=css(section.id);
      c.stroke(section.path);
    }
  }
  const drawSample=()=>{
    const sample=$('surfacePreview'), c=sample.getContext('2d');
    layFabric(c,draft,0,0,sample.width,sample.height,20);
    const shade=rgbFromHex(draft.color),lab=threadLab(shade);
    c.drawImage(mini,0,0);
    if (total) {
      c.fillStyle=darkColor(shade)?'#ffffff40':'#152b2533';
      c.fillRect(300,30,2,136);
    }
    const spacing=Math.min(115,560/Math.max(1,threads.length));
    const close=[];
    c.lineCap='round';
    threads.forEach((id,i)=>{
      const x=606+(i-threads.length/2+.5)*spacing;
      const half=spacing*.36;
      const other=threadLab(chart.get(id).rgb);
      const delta=Math.hypot(...other.map((n,j)=>lab[j]-n));
      // Dark dyed cloth can obscure navy and deep green strands even
      // when the hue looks different on a backlit display.
      if(delta<(darkColor(shade)?.125:.090)) close.push({id,delta});
      c.beginPath();
      for (let y=53;y<145;y+=5) { c.moveTo(x-half,y+5);c.lineTo(x+half,y-5); }
      c.strokeStyle=css(id);c.lineWidth=4.5;c.stroke();
      c.strokeStyle='#ffffff38';c.lineWidth=1.3;c.stroke();
    });
    const colorName=Object.keys(canvasPalette).find(n=>canvasPalette[n]===draft.color) || draft.color.toUpperCase();
    const label=colorName+' · '+fabricTypes[draft.kind];
    const caption=$('canvasCaption');
    const nearest=close.sort((a,b)=>a.delta-b.delta)[0];
    const others=close.length>1?' and '+(close.length-1)+(close.length===2?' other':' others'):'';
    const hint=nearest ? thread(nearest.id)+others+' may blend in' :
      (total ? threads.length+(threads.length===1?' thread':' threads') : 'No stitches yet');
    caption.classList.toggle('lowContrast',!!nearest);
    caption.innerHTML='<strong>'+e(label)+'</strong><span>'+e(hint)+'</span>';
    sample.setAttribute('aria-label',label+' · '+(threads.map(thread).join(', ') || hint));
  };
  function updateDraft(typed=false) {
    if (!typed) hex.value=draft.color.toUpperCase();
    hex.removeAttribute('aria-invalid');
    $('applyCanvas').disabled=false;
    $('canvasHexHint').hidden=true;
    const rgb=rgbFromHex(draft.color);
    inputs.forEach((el,i)=>{el.value=rgb[i];el.nextElementSibling.value=rgb[i];});
    for (const b of all('[data-material]')) {
      const kind=b.dataset.material, tile=b.firstElementChild;
      layFabric(tile.getContext('2d'),{...draft,kind},0,0,tile.width,tile.height,20);
      active(b,draft.kind===kind);
    }
    all('[data-canvas-color]').forEach(b=>active(b,draft.color===b.dataset.canvasColor));
    drawSample();
    scheduleDraw();
  }
  all('[data-material]').forEach(b=>b.onclick=()=>{draft.kind=b.dataset.material;updateDraft();});
  all('[data-canvas-color]').forEach(b=>b.onclick=()=>{draft.color=b.dataset.canvasColor;updateDraft();});
  if (matched) $('matchProfile').onclick=()=>{draft.kind=matched;updateDraft();};
  hex.oninput=()=>{
    if (!/^#?[0-9a-f]{6}$/i.test(hex.value.trim())) {
      hex.setAttribute('aria-invalid','true'); $('applyCanvas').disabled=true;
      $('canvasHexHint').hidden=false; return;
    }
    draft.color='#'+hex.value.trim().slice(-6).toLowerCase();
    updateDraft(true);
  };
  hex.onkeydown=ev=>{if(ev.key==='Enter'){ ev.preventDefault();$('applyCanvas').click(); }};
  inputs.forEach(el=>el.oninput=()=>{
    draft.color='#'+inputs.map(input=>input.valueAsNumber.toString(16).padStart(2,'0')).join('');
    updateDraft();
  });
  $('defaultCanvas').onclick=()=>{draft.kind='cotton';draft.color=canvasPalette.Ivory;updateDraft();};
  $('cancelCanvas').onclick=()=>$('dialog').close();
  $('applyCanvas').onclick=()=>{
    applySurface(draft);
    if(rememberCanvas) send('surface',{surface:{kind:draft.kind,rgb:rgbFromHex(draft.color)}});
    $('dialog').close(); scheduleDraw();
  };
  updateDraft();
}
$('canvasFabric').onclick=chooseCanvas;

// The rail and the timeline index actual stops, including same-thread pauses.
// Previewing through a section never hides a layer in the exported design.
function updatePreviewTools() {
  syncPartialPreview();
  if (!desktop) return;
  const preview=view==='stitches' && !!plan && !!total;
  $('compare').hidden=view!=='stitches';
  $('compare').disabled=!preview || slicing || !!drag || !image?.naturalWidth;
  $('splitHandle').hidden=!preview || !comparing || !!drag?.preview;
  $('runSteps').hidden=!preview || slicing || !!drag || comparing;
  if ($('runSteps').hidden) $('stepHint').hidden=true;
  $('seekHint').hidden=true;
}
function renderRunSteps() {
  if (!desktop) return;
  const rail=$('runSteps');
  rail.innerHTML='<button data-all-steps title="Show the full design" aria-label="Show the full design">'+icon('layers')+'</button>'+
    sections.map((s,i)=>{
      const [r,g,b]=chart.get(s.id)?.rgb || [90,90,90];
      const dark=darkColor([r,g,b]);
      const label='Preview through section '+(i+1)+', '+thread(s.id)+', stitch '+fmt(s.end);
      return '<button data-step="'+i+'" style="--spool:'+css(s.id)+';--number:'+(dark?'white':'#06110e')+'" aria-label="'+e(label)+'">'+(i+1)+'</button>';
    }).join('');
  rail.dataset.current='';
  $('stepHint').hidden=true;
  updatePreviewTools();
}
function highlightStep() {
  if (!desktop || !total || slicing) return;
  const rail=$('runSteps');
  const current=position===total?'all':String(sections.findIndex(s=>position<=s.end));
  if (rail.dataset.current===current) return;
  rail.dataset.current=current;
  rail.querySelector('[aria-current]')?.removeAttribute('aria-current');
  rail.querySelector(current==='all'?'[data-all-steps]':'[data-step="'+current+'"]')?.setAttribute('aria-current','step');
}
$('runSteps').onclick=ev=>{
  const btn=ev.target.closest('button');
  if (!btn || slicing || !total) return;
  seek(btn.hasAttribute('data-all-steps')?total:sections[Number(btn.dataset.step)].end);
};
function stepHint(ev) {
  const b=ev.target.closest('[data-step]');
  const tip=$('stepHint');
  if (!b || slicing) {tip.hidden=true;return;}
  const i=Number(b.dataset.step), s=sections[i];
  const y=b.getBoundingClientRect().top-$('viewport').getBoundingClientRect().top;
  tip.style.top=Math.round(y+15)+'px';
  tip.innerHTML='<b>'+e(thread(s.id))+'</b><br>Preview to stitch '+fmt(s.end);
  tip.hidden=false;
}
$('runSteps').onpointerover=$('runSteps').onfocusin=stepHint;
$('runSteps').onpointerleave=$('runSteps').onfocusout=$('runSteps').onscroll=()=>$('stepHint').hidden=true;
$('seek').onpointermove=ev=>{
  if (!desktop || slicing || !total || ev.buttons) return;
  const box=$('seek').getBoundingClientRect(), tip=$('seekHint');
  const ratio=clamp((ev.clientX-box.left-7)/Math.max(1,box.width-14),0,1);
  const pos=Math.round(ratio*total);
  const section=sections.find(s=>s.end>=pos);
  tip.textContent=fmt(pos)+' · '+thread(section.id);
  tip.hidden=false;
  tip.style.left=(7+ratio*(box.width-14))+'px';
};
$('seek').onpointerleave=$('seek').onpointerdown=()=>$('seekHint').hidden=true;
function setComparison(on) {
  comparing=!!on;
  if (!comparing) splitPointer=null;
  active($('compare'),comparing);
  updatePreviewTools();
  scheduleDraw();
}
$('compare').onclick=()=>{
  if (!settings || $('compare').disabled) return;
  setComparison(!comparing);
  if (comparing) {
    split=50;
    $('splitHandle').focus({preventScroll:true});
  }
};
function moveSplit(ev) {
  const box=canvas.getBoundingClientRect();
  split=clamp(Math.round(100*(ev.clientX-box.left-22)/(box.width-22)),0,100);
  scheduleDraw();
}
$('splitHandle').onpointerdown=ev=>{
  if (ev.button!==0 || splitPointer!==null) return;
  splitPointer=ev.pointerId;
  $('splitHandle').setPointerCapture(splitPointer);
  moveSplit(ev);
};
$('splitHandle').onpointermove=ev=>{ if (splitPointer===ev.pointerId) moveSplit(ev); };
$('splitHandle').onpointerup=$('splitHandle').onpointercancel=$('splitHandle').onlostpointercapture=ev=>{
  if (splitPointer===ev.pointerId) splitPointer=null;
};
$('splitHandle').onkeydown=ev=>{
  const delta=ev.shiftKey?10:1;
  const next={ArrowLeft:split-delta,ArrowRight:split+delta,ArrowDown:split-delta,
    ArrowUp:split+delta,Home:0,End:100}[ev.key];
  if (next!==undefined) {
    ev.preventDefault(); split=clamp(next,0,100); scheduleDraw();
  }
};
function drawArtwork(s) {
  if (!image?.naturalWidth) return;
  ctx.save(); ctx.translate(s.x,s.y); ctx.rotate(s.rotation*Math.PI/180);
  if (s.mirror) ctx.scale(-1,1);
  const height=s.width * source.height/source.width;
  ctx.drawImage(image,-s.width/2,-height/2,s.width,height);
  ctx.restore();
}
function drawComparison({w,h,ox,oy,scale},s) {
  // Clip in the same model coordinates as the stitch plan. Source rotation,
  // mirroring, zoom, hoop offsets and panning all stay aligned.
  const x=22+(w-22)*split/100;
  const handle=$('splitHandle');
  handle.style.left=clamp(x,39,w-17)+'px';
  handle.dataset.side=x<120?'left':w-x<100?'right':'';
  handle.setAttribute('aria-valuenow',split);
  handle.setAttribute('aria-valuetext',split+'% original, '+(100-split)+'% stitches');
  for (const original of [true,false]) {
    const start=original?0:x, width=original?x:w-x;
    ctx.save(); ctx.beginPath();
    ctx.rect((start-ox)/scale,-oy/scale,width/scale,h/scale);
    ctx.clip();
    if (original) drawArtwork(s);
    else drawStitches(scale);
    ctx.restore();
  }
}
function scheduleDraw() {
  if (!frame) frame = requestAnimationFrame(() => { frame = 0; draw(); });
}
function metrics() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  const [hw,hh] = hoops[settings.hoop];
  const base = Math.max(.25, Math.min((w-138)/hw, (h-169)/hh));
  return {w,h,hw,hh,scale:base*zoom, ox:(w+22)/2+pan.x, oy:(h+26)/2+pan.y};
}
function box(x,y,w,h,r=0,fill=null,stroke=null,width=1) {
  ctx.beginPath();
  if (typeof ctx.roundRect==='function') ctx.roundRect(x,y,w,h,r);
  else {
    // Older WKWebView versions predate CanvasRenderingContext2D.roundRect.
    const d=Math.min(w/2,h/2,r);
    ctx.moveTo(x+d,y);
    ctx.arcTo(x+w,y,x+w,y+h,d);
    ctx.arcTo(x+w,y+h,x,y+h,d);
    ctx.arcTo(x,y+h,x,y,d);
    ctx.arcTo(x,y,x+w,y,d);
    ctx.closePath();
  }
  if (fill) { ctx.fillStyle=fill; ctx.fill(); }
  if (stroke) { ctx.lineWidth=width; ctx.strokeStyle=stroke; ctx.stroke(); }
}
function line(x1,y1,x2,y2,color,width=1) {
  ctx.beginPath(); ctx.moveTo(x1,y1); ctx.lineTo(x2,y2);
  ctx.strokeStyle=color; ctx.lineWidth=width; ctx.stroke();
}
function ruler({w,h,scale,ox,oy}) {
  ctx.save();
  ctx.font='10px -apple-system, "Segoe UI", sans-serif';
  ctx.textAlign='center'; ctx.textBaseline='middle';
  ctx.fillStyle='#f8faf8';
  ctx.fillRect(0,0,w,22); ctx.fillRect(0,0,22,h);
  line(0,21.5,w,21.5,'#cbd2cd'); line(21.5,0,21.5,h,'#cbd2cd');
  const major = [1,2,5,10,20,50,100,200,500].find(n => n*scale>=40) || 1000;
  const minor = major/5;
  for (const axis of ['x','y']) {
    const center = axis==='x'?ox:oy, length = axis==='x'?w:h;
    for (let n = Math.ceil((22-center)/(scale*minor)); n*scale*minor+center <= length; n++) {
      const px = Math.floor(n*scale*minor+center)+.5;
      const label = n%5===0, tick = label?6:3;
      if (axis==='x') line(px,22-tick,px,21,label?'#718882':'#aebcb7');
      else line(22-tick,px,21,px,label?'#718882':'#aebcb7');
      if (label && px > 35 && px < length-13) {
        ctx.save();
        ctx.translate(axis==='x'?px:8, axis==='x'?8:px);
        if (axis==='y') ctx.rotate(-Math.PI/2);
        ctx.fillStyle=n===0?'#006458':'#667670';
        ctx.fillText(String(Math.round(n*minor)),0,0);
        ctx.restore();
      }
    }
  }
  ctx.fillStyle='#f8faf8'; ctx.fillRect(0,0,21,21);
  ctx.fillStyle='#5e726c'; ctx.fillText('mm',10.5,10.5);
  ctx.restore();
}
function hoop({hw,hh,scale}) {
  const x = hw*scale/2, y = hh*scale/2;
  const r = Math.min(20*zoom, x*.17, y*.17);
  const a = clamp(Math.sqrt(zoom),.8,2.4);
  // A small mounting tab and two inset rings keep the hoop distinct from
  // its dashed rectangular sewing field, including at the four corners.
  ctx.save();
  ctx.shadowColor='#17292126'; ctx.shadowBlur=14*a; ctx.shadowOffsetY=6*a;
  box(-x-35*a,-33*a,52*a,66*a,7*a,'#b5c5bd','#92a89d');
  box(-x-17*a,-y-17*a,2*x+34*a,2*y+34*a,r+13*a,'#cbdbd3','#90a69a');
  ctx.restore();
  box(-x-31*a,-28*a,10*a,56*a,3*a,'#e1e9e3','#adbbb2');
  for (const k of [-1,1]) box(-x-29*a,k*21*a-3*a,6*a,6*a,3*a,'#91a39b','#f2f7f4');
  const rim = ctx.createLinearGradient(-x,-y,x,y);
  rim.addColorStop(0,'#edf4ef'); rim.addColorStop(.4,'#d7e5df'); rim.addColorStop(1,'#c6d6cc');
  box(-x-16*a,-y-16*a,2*x+32*a,2*y+32*a,r+12*a,rim,'#ffffffaa',1);
  box(-x-11*a,-y-11*a,2*x+22*a,2*y+22*a,r+8*a,null,'#a4b9ae',1.1);
  const surface=proofSurface();
  const dark=darkColor(rgbFromHex(surface.color));
  box(-x-8*a,-y-8*a,2*x+16*a,2*y+16*a,r+5*a);
  ctx.save();
  ctx.clip();
  layFabric(ctx,surface,-x-8*a,-y-8*a,2*x+16*a,2*y+16*a,scale);
  ctx.restore();
  ctx.lineWidth=1.3;ctx.strokeStyle='#8ba496';ctx.stroke();
  for (const k of [-1,1]) {
    line(0,(y+8*a)*k,0,(y+16*a)*k,'#4e8d7d',2);
    line((x+8*a)*k,0,(x+16*a)*k,0,'#4e8d7d',2);
  }
  if (grid) {
    const step = scale < 1.5 ? 20 : scale < 6 ? 10 : scale < 16 ? 5 : 1;
    const minor=dark?'#efffff42':'#174d4429', center=dark?'#efffff66':'#195d4636';
    for (let n=0; n<hw/2; n+=step) {
      for (const k of n?[-1,1]:[1]) line(k*n*scale,-y,k*n*scale,y,n?minor:center,n?.85:1.2);
    }
    for (let n=0; n<hh/2; n+=step) {
      for (const k of n?[-1,1]:[1]) line(-x,k*n*scale,x,k*n*scale,n?minor:center,n?.85:1.2);
    }
  }
  ctx.setLineDash([4,4]);
  box(-x,-y,2*x,2*y,3,null,dark?'#efffffb8':'#345f5290');
  ctx.setLineDash([]);
}
function buildTrace(shapes) {
  traced = shapes.map(shape => {
    const path = new Path2D();
    for (const ring of shape.paths) {
      if (!ring.length) continue;
      path.moveTo(...ring[0]);
      for (let i=1;i<ring.length;i++) path.lineTo(...ring[i]);
      path.closePath();
    }
    let x0=Infinity,y0=Infinity,x1=-Infinity,y1=-Infinity;
    for (const ring of shape.paths) for (const [x,y] of ring) {
      x0=Math.min(x,x0); y0=Math.min(y,y0); x1=Math.max(x,x1); y1=Math.max(y,y1);
    }
    const [w,h]=size(settings);
    const ix=clamp(Math.floor(((x0+x1)/2-settings.x)/w*3+1.5),0,2);
    const iy=clamp(Math.floor(((y0+y1)/2-settings.y)/h*3+1.5),0,2);
    const location=['Top','Middle','Bottom'][iy]+' '+['left','center','right'][ix];
    let twiceArea=0;
    for(const ring of shape.paths) for(let j=0,k=ring.length-1;j<ring.length;k=j++){
      twiceArea+=ring[k][0]*ring[j][1]-ring[j][0]*ring[k][1];
    }
    return {path,area:Math.abs(twiceArea)/2,thread:shape.thread,source:shape.source,region:shape.region,excluded:shape.excluded,
      background:!!shape.background,rgb:shape.rgb,layer:shape.layer===undefined?shape.source:shape.layer,
      bounds:shape.bounds,sewn:shape.sewn||0,location,traceSize:dimensions([x1-x0,y1-y0])};
  });
}
function shapeAt(x,y) {
  if (!stableTrace()) return null;
  ctx.save(); ctx.resetTransform();
  let hit = null;
  for (let i=traced.length-1; i>=0; i--) {
    if (ctx.isPointInPath(traced[i].path,x,y,'evenodd')) { hit = traced[i]; break; }
  }
  ctx.restore();
  return hit;
}
function compareOriginal(on) {
  originalTrace=on;
  active($('originalTrace'),on); scheduleDraw();
}
$('originalTrace').onclick=()=>compareOriginal(!originalTrace);
function renderViewHint() {
  const mode=view==='artwork'?'Arrange the design. Drag to move or drag a corner to resize.':
    view==='trace'?'Trace. Select a shape or use the areas list in Zones.':
    comparing?'Compare original artwork and stitches. Move the divider to compare.':
    'Stitch preview. '+(desktop?'Scroll to zoom.':'Pinch to zoom. Drag to pan.');
  const s=drag?.preview||settings;
  const labelText=mode+' Hoop '+s.hoop+'. '+(s.x||s.y?'Position X '+mm(s.x)+' mm, Y '+mm(s.y)+' mm.':'Centered.')+
    ' '+fabricTypes[proofSurface().kind]+' '+proofSurface().color+'.';
  if(canvas.getAttribute('aria-label')!==labelText) canvas.setAttribute('aria-label',labelText);
  if (!desktop) return;
  const line=$('viewHint');
  let label='';
  if (view==='artwork') label='Drag to move · Drag a corner to resize · Shift-drag to pan.';
  else if (view==='trace') {
    if (hoverGroup!==null) {
      const match=groupMembers(hoverGroup);
      if (match.length) {
        const name=groupBy==='source'?sourceName(match[0]):thread(hoverGroup);
        label=name+' · '+threadCount(match.length,'matching area')+' · Select to edit together';
      }
    } else if (hoveredShape) {
      const t=hoveredShape;
      const name=t.thread===fromColor(t)?sourceName(t):sourceName(t)+' → '+thread(t.thread);
      label=name+' · Area '+(t.region+1)+' · '+(t.excluded?'Skipped':t.traceSize);
    }
    if (!label) label=quickSkip?'Select a shape to skip or restore it. Skipped shapes have dashed edges.':
      chosen.size?threadCount(chosen.size,'selected area')+' · '+mod+'click to change the selection.':
      'Choose a shape on the hoop or a color in Zones to edit all matching areas.';
  }
  if (line.textContent!==label) line.textContent=label;
  line.hidden=!label;
}
function drawTrace(scale) {
  // A single clip lets the exact stitch paths remain visible inside the
  // selected trace while other areas stay easy to target.
  const mask=!originalTrace && hoverGroup===null && chosen.size && plan && !slicing && typeof Path2D.prototype.addPath==='function'?new Path2D():null;
  const styled=new Set(settings.zones.map(zoneKey));
  for (const shape of traced) {
    const color=css(shape.thread);
    ctx.save();
    ctx.fillStyle=color;
    if (mask && chosen.has(zoneKey(shape)) && !shape.excluded) mask.addPath(shape.path);
    const peeking=hoverGroup!==null && !shape.excluded && regionGroup(shape)===hoverGroup;
    ctx.globalAlpha=shape.excluded ? .12 : hoverGroup!==null ? (peeking?1:.2) : chosen.size && !chosen.has(zoneKey(shape)) ? .4 : mask ? .1 : 1;
    if (!originalTrace) ctx.fill(shape.path,'evenodd');
    if (!originalTrace && !shape.excluded && settings.precise_trace) {
      ctx.globalAlpha=.44;ctx.lineWidth=.8/scale;ctx.strokeStyle='#273d43';
      ctx.stroke(shape.path);
    }
    const custom=styled.has(zoneKey(shape)), selected=chosen.has(zoneKey(shape));
    if (!originalTrace && custom && !shape.excluded) {
      ctx.globalAlpha=1;
      ctx.lineWidth=2/scale;
      ctx.strokeStyle='#e7a127';
      ctx.stroke(shape.path);
    }
    if (shape.excluded || shape===hoveredShape || selected || peeking) {
      ctx.globalAlpha=1;
      if (shape.excluded) ctx.setLineDash([3/scale,3/scale]);
      ctx.lineWidth=(shape.excluded && !selected?2.5:4)/scale;
      ctx.strokeStyle='#faf9f2';
      ctx.stroke(shape.path);
      ctx.strokeStyle=selected?'#bf4629':shape===hoveredShape || peeking?'#006658':'#bf5129';
      ctx.lineWidth=(shape===hoveredShape || selected || peeking?2:1.15)/scale;
      ctx.stroke(shape.path);
    }
    ctx.restore();
  }
  if(mask) {
    ctx.save(); ctx.clip(mask,'evenodd');
    drawStitches(scale,true); ctx.restore();
  }
}
function drawStitches(scale,selection=false) {
  const upto=selection?total:position;
  let needle=null;
  ctx.lineCap=ctx.lineJoin='round';
  for (const section of sections) {
    if (upto <= section.start) break;
    const count=Math.min(upto,section.end)-section.start;
    const full=count===section.points.length;
    const path=full?section.path:new Path2D();
    if (!full) {
      for (let i=0;i<count;i++) {
        const {x,y,px,py}=section.points[i];
        path.moveTo(x,y); path.lineTo(px,py);
      }
    }
    needle=section.points[count-1];
    // Multiple strokes approximate a round strand with a narrow specular edge.
    ctx.strokeStyle=css(section.id);
    ctx.lineWidth=Math.max(.38,.93/scale);
    ctx.stroke(path);
    if (scale>=3.2) {
      ctx.save();
      ctx.translate(.05,.06);
      ctx.strokeStyle='#131c181e'; ctx.lineWidth=.21; ctx.stroke(path);
      ctx.translate(-.10,-.12);
      ctx.strokeStyle='#ffffff38'; ctx.lineWidth=.085; ctx.stroke(path);
      ctx.restore();
    }
  }
  if (jumps && !selection) {
    ctx.beginPath();
    for (const section of sections) for (const j of section.travel) {
      if (j.after>=position) break;
      ctx.moveTo(j.x,j.y); ctx.lineTo(j.px,j.py);
    }
    ctx.setLineDash([4/scale,3/scale]);
    ctx.strokeStyle='#d95520eb'; ctx.lineWidth=1.4/scale; ctx.stroke();
    ctx.setLineDash([]);
  }
  if (needle && upto<total) {
    const r=4.5/scale;
    box(needle.px-r,needle.py-r,2*r,2*r,r,'#e56b2c','white',2/scale);
  }
}
function draw() {
  if (!settings) return;
  renderViewHint();
  const m=metrics(), {w,h,scale,ox,oy}=m;
  const dpr=window.devicePixelRatio || 1;
  if (canvas.width!==Math.round(w*dpr) || canvas.height!==Math.round(h*dpr)) {
    canvas.width=Math.round(w*dpr); canvas.height=Math.round(h*dpr);
  }
  ctx.setTransform(dpr,0,0,dpr,0,0);
  ctx.clearRect(0,0,w,h);
  ctx.save(); ctx.translate(ox,oy);
  hoop(m);
  const s=drag?.preview || settings;
  const [dw,dh]=size(s);
  ctx.scale(scale,scale);
  if (view==='artwork' || (view==='trace' && originalTrace) || (!plan && !(view==='trace' && traced.length)) || drag?.preview) {
    drawArtwork(s);
    if(view==='trace' && originalTrace)drawTrace(scale);
  } else {
    ctx.save();
    if (slicing) ctx.globalAlpha=.48;
    if (view==='trace') drawTrace(scale);
    else if (comparing) drawComparison(m,s);
    else drawStitches(scale);
    ctx.restore();
  }
  if (view!=='trace' && (drag?.preview || hover || view==='artwork')) {
    const color=darkColor(rgbFromHex(proofSurface().color))?'#95ffe5':'#047865';
    box(s.x-dw/2,s.y-dh/2,dw,dh,0,null,color,1/scale);
    for (const a of [-1,1]) for (const b of [-1,1]) {
      box(s.x+a*dw/2-4/scale,s.y+b*dh/2-4/scale,8/scale,8/scale,1/scale,'white',color,1.3/scale);
    }
  }
  ctx.restore();
  ruler(m);
}
function setView(which) {
  if(which!=='trace') {quickSkip=false;compareOriginal(false);}
  active($('editZone'),!quickSkip);
  active($('skipAreas'),quickSkip);
  if (which!=='stitches') pause();
  if (view!==which) { panMode=false; active($('pan'),false); }
  view=which;
  hoveredShape=null; hoverGroup=null; hover=false;
  all('[data-view]').forEach(b => active(b,b.dataset.view===view));
  if (view==='artwork' && !$('zonePanel').hidden) showPanel('setup');
  active($('previewZone'),view==='stitches');
  active($('chooseZone'),view==='trace');
  $('traceTools').hidden=view!=='trace';
  $('dimensions').hidden=view==='trace';
  $('jumps').disabled=view!=='stitches';
  if (view!=='stitches') setComparison(false);
  updatePreviewTools();
  scheduleDraw();
}
function resetZoom() { pan={x:0,y:0}; zoom=1; showZoom(); }
function showZoom() {
  $('zoomText').textContent=Math.round(zoom*100)+'%';
  $('zoomOut').disabled=zoom<=.25;
  $('zoomIn').disabled=zoom>=14;
  scheduleDraw();
}
function changeZoom(factor, point) {
  if (!settings) return;
  const m=metrics(), next=clamp(zoom*factor,.25,14);
  const dx=point?point.x-m.ox:-pan.x, dy=point?point.y-m.oy:-pan.y;
  pan.x+=dx*(1-next/zoom);
  pan.y+=dy*(1-next/zoom);
  zoom=next;
  showZoom();
}
function local(ev) {
  const box=canvas.getBoundingClientRect();
  return {x:ev.clientX-box.left,y:ev.clientY-box.top};
}
function hit(point) {
  if (point.x<22 || point.y<22) return {type:'ruler',cursor:'default'};
  if (panMode) return {type:'pan'};
  const m=metrics();
  const x=(point.x-m.ox)/m.scale, y=(point.y-m.oy)/m.scale;
  if (view==='trace') {
    const shape=shapeAt(x,y);
    return {type:shape?'trace':'pan',shape,x,y};
  }
  const [w,h]=size(settings);
  const a=x-settings.x, b=y-settings.y;
  const edgeX=Math.abs(a)-w/2, edgeY=Math.abs(b)-h/2;
  if (Math.max(Math.abs(edgeX),Math.abs(edgeY))*m.scale<=8)
    return {type:'resize',cursor:a*b>0?'nwse-resize':'nesw-resize',x,y};
  return {type:edgeX<=0 && edgeY<=0?'move':'pan',x,y};
}
canvas.onpointerdown = ev => {
  if (!settings || busy() || drag || ev.button>1) return;
  cancelExport();
  const point=local(ev), info=hit(point);
  if (info.type==='ruler') return;
  if (view==='trace' && !stableTrace()) { toast('Updating the trace · Try again when ready'); return; }
  const type=ev.button===1 || ev.shiftKey?'pan':info.type;
  $('save').disabled=$('export').disabled=$('svg').disabled=true;
  drag={...info,type,point,pointer:ev.pointerId,pan:{...pan},scale:metrics().scale};
  canvas.setPointerCapture(ev.pointerId);
  if (type!=='pan') pause();
  canvas.style.cursor=info.cursor || (type==='pan'?'grabbing':type==='trace'?'pointer':'move');
};
canvas.onpointermove = ev => {
  if (!settings) return;
  const point=local(ev);
  if (!drag) {
    const info=hit(point);
    canvas.style.cursor=ev.shiftKey?'grab':info.cursor || ({move:'move',pan:'grab',trace:'pointer'}[info.type]);
    const oldHover=hover, oldShape=hoveredShape;
    hover=info.type==='move' || info.type==='resize';
    hoveredShape=info.shape;
    if (oldHover!==hover || oldShape!==hoveredShape) scheduleDraw();
    return;
  }
  if (ev.pointerId!==drag.pointer) return;
  const dx=point.x-drag.point.x, dy=point.y-drag.point.y;
  if (drag.type==='trace' && Math.hypot(dx,dy)>5) {
    drag.type='pan'; canvas.style.cursor='grabbing';
  }
  if (drag.type==='pan') {
    pan={x:drag.pan.x+dx,y:drag.pan.y+dy};
  } else if (drag.type==='move' || drag.type==='resize') {
    const s=drag.preview={...settings};
    if (drag.type==='move') { s.x+=dx/drag.scale; s.y+=dy/drag.scale; }
    else {
      const [w,h]=size(s);
      const [hw,hh]=hoops[s.hoop];
      const dw=Math.sign(drag.x-s.x)*dx/drag.scale, dh=Math.sign(drag.y-s.y)*dy/drag.scale;
      const scale=1+2*(w*dw+h*dh)/(w*w+h*h);
      const max=Math.min((hw-2*Math.abs(s.x))/w,(hh-2*Math.abs(s.y))/h);
      s.width=clamp(Math.floor(s.width*Math.min(max,scale)*10)/10,1,200);
    }
    clampPosition(s);
    const [w,h]=size(s);
    $('width').value=mm(w); $('height').value=mm(h);
    $('x').value=mm(s.x); $('y').value=mm(s.y);
    $('dimensions').textContent='Artwork '+dimensions([w,h])+' · Release to update stitches';
  }
  scheduleDraw();
};
function cancelGesture() {
  const d=drag; drag=null;
  if (d && canvas.hasPointerCapture(d.pointer)) canvas.releasePointerCapture(d.pointer);
  if (settings) { renderControls(true); updateStats(); }
  canvas.style.cursor='grab'; scheduleDraw();
}
canvas.onpointerup = ev => {
  if (!drag || drag.pointer!==ev.pointerId) return;
  const d=drag; drag=null;
  const point=local(ev);
  if (d.preview) edit(s => {s.x=d.preview.x; s.y=d.preview.y; s.width=d.preview.width;});
  if (d.type==='trace' && d.shape && Math.hypot(point.x-d.point.x,point.y-d.point.y)<=5) {
    const t=hit(point).shape;
    if (t && zoneKey(t)===zoneKey(d.shape)) {
      if (!quickSkip) {
        if ($('zonePanel').hidden) openAreas();
        selectAreas([t],isMulti(ev),true);
      } else setExcluded([t],!t.excluded);
    }
  }
  if(d.type==='pan' && !panMode && !d.shape && view==='trace' && chosen.size && Math.hypot(point.x-d.point.x,point.y-d.point.y)<=4)selectAreas([]);
  renderControls(true); updateStats();
  canvas.style.cursor='grab'; scheduleDraw();
};
canvas.onpointercancel=canvas.onlostpointercapture=ev=>{if(drag?.pointer===ev.pointerId) cancelGesture();};
window.addEventListener('blur',()=>{ if (drag) cancelGesture(); });
$('pan').onclick=()=>{panMode=!panMode;active($('pan'),panMode);canvas.style.cursor=panMode?'grab':'default';};
canvas.onpointerleave = () => { hover=false; hoveredShape=null; scheduleDraw(); };
canvas.onwheel = ev => {
  ev.preventDefault();
  if (!drag) changeZoom(Math.exp(clamp(-ev.deltaY*(ev.deltaMode===1?.06:.002),-.6,.6)),local(ev));
};
$('zoomIn').onclick=() => changeZoom(1.25);
$('zoomOut').onclick=() => changeZoom(.8);
$('zoomText').onclick=$('home').onclick=resetZoom;
$('grid').onclick=() => { grid=!grid; active($('grid'),grid); scheduleDraw(); };
$('jumps').onclick=() => { jumps=!jumps; active($('jumps'),jumps); scheduleDraw(); };
new ResizeObserver(scheduleDraw).observe($('viewport'));

const isSingle = rows => rows.length > 1 && rows.every(r => r.thread === rows[0].thread);
$('single').onchange = () => {
  const rows=layers(), id=rows.find(r=>r.enabled)?.thread;
  if (id===undefined) return;
  const single=$('single').checked;
  const restore=()=>{
  edit(s=>{
    if (single) {
      s.multicolor={order:clone(s.order),marks:s.marks.slice()};
      s.order=rows.map(r=>({...r,thread:id,pause:false,stops:0}));
      s.marks=[];
    } else {
      const backup=s.multicolor;
      s.order=backup?.order || rows.map(r=>({...r,thread:palette[r.source]}));
      s.marks=backup?.marks || s.marks;
      delete s.multicolor;
    }
  },{keepMarks:true});
  toast(single?'Single thread · Your multicolor settings are saved':'Multicolor settings restored');
  setView('stitches');
  };
  if (!single && settings.multicolor) {
    const original=settings.multicolor.order.length ? settings.multicolor.order : palette.map((_,source)=>({source,enabled:true}));
    if (settings.marks.length || rows.some((r,i)=>r.stops || r.pause || r.enabled!==original[i]?.enabled || r.source!==original[i]?.source)) {
      modal('Restore multicolor settings?', '<p>This restores your previous spools, layer order and pauses. Changes made to layer order, visibility and pauses in Single thread will be replaced. You can undo this switch.</p><div class="resetActions"><button class="primary button" id="restoreColor">Restore multicolor</button><button class="button" id="staySingle">Cancel</button></div>');
      $('single').checked=true;
      $('restoreColor').onclick=()=>{ $('dialog').close(); restore(); };
      $('staySingle').onclick=()=>$('dialog').close();
      return;
    }
  }
  restore();
};
$('singleChoice').onclick=() => chooseColor(0,true);
$('includeAll').onclick=() => setExcluded(traced,false);
$('svg').onclick=() => fileAction('svg');
$('guide').onclick=() => {
  if (typeof window.showMachineGuide==='function') window.showMachineGuide();
  else $('help').click();
};
$('help').onclick=() => {
  modal('LaGnome guide',
    '<img class="guideGnome" alt="" src="'+e($('mascot').src)+'"><h3>Prepare your image</h3><p>Open an image or drag it here. Choose a hoop and drag the design or a corner to move or scale it. Hold Shift while dragging to pan. Scroll to zoom and press 0 to fit.</p>'+
    '<h3>Trace areas</h3><p>Trace shows the vector regions used for stitching. Adjust Trace smoothing in Setup to soften stepped edges. Select a shape to keep, skip or recolor it. Quick skip toggles sewing with one click. Use Simplify trace for specks and Black outline for a final black edge. Open Zones and choose a color for all its active areas, or click a shape. Select multiple combines colors and shapes. Press 4 to find individual areas. Use arrows to move, Enter to select and Space to skip or restore. Preview stitches shows the result. Changing size, orientation, color count, background or cleanup retraces the artwork and resets area choices.</p>'+
    '<h3>Try twelve fills</h3><p>Choose a profile and a pattern in either order. Bold logo keeps 0.40 mm spacing when you pick Wave. Adjust Pattern size for repeating motifs. Local patterns follow the profile density until you override it. Lock all settings to keep a recipe. Choose Patterns to browse all twelve fills or open Pattern sampler below.</p>'+
    '<h3>Choose thread</h3><p>Color changes automatically add stops. Single thread preserves regions and remaps them to one spool. For a solid silhouette, set Max colors to 1. Editing colors or background resets thread assignments.</p>'+
    '<h3>Slice and preview</h3><p>Edits update the plan automatically. Slice rebuilds it. Press Space to simulate, enter a stitch number or use the arrows to step through stitches and P to pin a pause. Switch jump lines with J or the grid with G. The playback speed is for inspection only.</p>'+
    '<h3>Catalogue</h3><p>Import older .loom projects or choose Save current to keep an editable copy here. Auto-add stores a version on this device when you save a project or export JEF.</p>'+
    '<h3>Save and export</h3><p>Save a .loom project for editing. Export JEF for the machine. Use a machine-formatted USB drive and place the JEF file in Embf5/MyDesign. Verify the hoop, placement and stops on a test piece first.</p>'+
    '<h3>Sample designs</h3><div class="demos"><button id="demo" class="outline button">Luna moth</button><button id="gnomeDemo" class="primary button">LaGnome</button><button id="patternDemo" class="outline button">Pattern sampler</button></div>');
  $('patternDemo').onclick=() => { $('dialog').close(); send('sampler'); };
  $('gnomeDemo').onclick=() => { $('dialog').close(); send('mascot'); };
  $('demo').onclick=() => { $('dialog').close(); send('demo'); };
};
document.addEventListener('keydown',ev => {
  if (document.querySelector('dialog[open]') || !$('overlay').hidden) return;
  const key=ev.key.toLowerCase(), modKey=ev.ctrlKey || ev.metaKey;
  if (ev.defaultPrevented) return;
  if (drag || dragRow) {
    if (key==='escape' && drag) cancelGesture();
    if (modKey && ['s','e','o'].includes(key)) toast('Finish dragging before using file actions.');
    ev.preventDefault(); return;
  }
  if (key==='f1') { ev.preventDefault(); $('guide').click(); return; }
  if (ev.target.matches('input:not([type=range]), select, textarea')) {
    if (!modKey || !['s','o','e','enter'].includes(key)) return;
    ev.target.blur();
    if (document.querySelector('dialog[open]')) { ev.preventDefault(); return; }
  }
  if (modKey) {
    const id={o:'open',s:'save',z:ev.shiftKey?'redo':'undo',y:'redo',e:'export',enter:'slice'}[key];
    if (id) {
      ev.preventDefault();
      if (id==='export') fileAction('export');
      else $(id).click();
    }
    return;
  }
  if (!settings || ev.altKey || ev.target.matches('[data-smoothing]')) return;
  if (key===' ' && ev.target.matches('summary,button:focus-visible,input,select')) return;
  if (ev.target.matches('summary') && key==='enter') return;
  if (key==='4') {
    ev.preventDefault();
    $('zones').click(); $('zoneList').open=true; renderZone(); $('zoneSearch').focus();
    return;
  }
  const fn={
    ' ':play, f1:()=>$('guide').click(), p:()=>$('mark').click(), g:()=>$('grid').click(), j:()=>$('jumps').click(),
    '0':resetZoom,'-':()=>changeZoom(.8),'+':()=>changeZoom(1.25),'=':()=>changeZoom(1.25),
    '1':()=>setView('artwork'),'2':()=>setView('stitches'),'3':openAreas,
    c:()=>{if(desktop && view==='stitches')$('compare').click();},
    escape:()=>{
      if(comparing) {setComparison(false);$('compare').focus({preventScroll:true});}
      else if(!$('zonePanel').hidden)$('clearPick').click();
    },
    r:()=>$('rotate').click(),m:()=>$('mirror').click(), '?':()=>$('help').click(),
    arrowleft:()=>seek(position-(ev.shiftKey?100:1)),arrowright:()=>seek(position+(ev.shiftKey?100:1))
  }[key];
  if (fn) { ev.preventDefault(); fn(); }
});
$('setup').inert=$('sequence').inert=true;
$('slice').disabled=true;
/* insert-fabric-controller */
// The native store owns all catalogue files. Cards carry no paths or embedded projects.
const catalogue = (() => {
  const panel=$('library'), form=$('designAction'), scroller=$('catalogueScroll');
  const search=$('findDesign'), hoop=$('hoopFilter'), sort=$('catalogueSort'), favorites=$('onlyFavorites');
  const perPage=12;
  let items=[], page=0, revision=0, pending='', automatic=true, focusKey='', images={};
  function notice(text,warning=false){
    $('catalogueStatus').textContent=text;
    $('catalogueStatus').classList.toggle('warn',warning);
    $('catalogueStatus').hidden=!text;
  }
  function request(action,fields={}){
    if(pending)return;
    pending=action;
    panel.setAttribute('aria-busy','true');
    for(const node of panel.children)if(node!==$('catalogueStatus'))node.inert=true;
    notice(({list:'Loading designs…',import:'Checking and adding designs…',backup:'Preparing your backup…',open:'Opening design…',add:'Saving a copy…'})[action]||'Updating catalogue…');
    send('catalogue',{action,...fields});
  }
  function unlock(){
    pending='';
    panel.setAttribute('aria-busy','false');
    for(const node of panel.children)node.inert=false;
  }
  function dismiss(){
    if(form.open)form.close();
    if(panel.open)panel.close();
    revision++;
    items=[];images={};$('designCards').replaceChildren();unlock();
  }
  function back(){
    if(form.open)form.close();
    else if(!pending)dismiss();
  }
  panel.oncancel=ev=>{ev.preventDefault();back();};
  $('closeLibrary').onclick=back;
  $('cancelDesign').onclick=back;
  function reset(){
    search.value='';hoop.value='';sort.value='recent';active(favorites,false);
    page=0;focusKey='';
  }
  function show(){
    if(busy()||drag||dragRow||panel.open||document.querySelector('dialog[open]'))return;
    pause();reset();
    $('saveDesign').disabled=!settings;
    $('libraryEmpty').hidden=$('libraryPages').hidden=$('catalogueTools').hidden=true;
    $('catalogueCount').textContent='On this device';
    panel.showModal();
    request('list');
  }
  function placeImages(){
    for(const img of panel.querySelectorAll('img[data-thumb]')){
      const url=images[img.dataset.thumb];
      if(url && url.startsWith('data:image/png;base64,')){
        img.src=url;img.hidden=false;
        img.previousElementSibling.hidden=true;
      }
    }
  }
  function card(item){
    const key=item.key,title=e(item.name);
    const date=new Date(item.modified);
    const saved=date.toLocaleDateString(undefined,{month:'short',day:'numeric',year:'numeric'})+' · '+date.toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'});
    const spools=item.threads.slice(0,7).map(id=>'<i style="background:'+css(id)+'" title="'+e(thread(id))+'"></i>').join('');
    const stats=item.stitches ? fmt(item.stitches)+' stitches' : 'Artwork only';
    return '<article class="designTile">'+
      '<button class="openDesign" data-open="'+key+'" aria-label="Open '+title+'" title="'+title+' · '+e(date.toLocaleString())+'">'+
      '<span class="designPreview"><span>'+icon('image')+'</span><img hidden alt="" data-thumb="'+key+'"></span>'+
      '<span class="designMeta"><strong>'+title+'</strong><span>'+stats+'</span><span>'+dimensions(item.size)+'</span></span></button>'+
      '<span class="designHoop">Hoop '+e(item.hoop)+'</span>'+
      '<button class="designStar" aria-label="Favorite '+title+'" title="Favorite" aria-pressed="'+item.favorite+'" data-star="'+key+'">'+icon('star')+'</button>'+
      '<div class="designDetails"><span class="designSwatches" aria-label="'+item.threads.length+' spools">'+spools+'</span>'+
      '<button data-options="'+key+'" aria-label="Options for '+title+'" title="Design options">'+icon('dots')+'</button></div>'+
      '<span class="designDate" title="'+e(date.toLocaleString())+'">'+e(saved)+'</span></article>';
  }
  function matches(){
    const q=search.value.toLocaleLowerCase().trim();
    return items.filter(d=>(!q||[d.name,d.source,...d.threads.map(thread)].join(' ').toLocaleLowerCase().includes(q)) &&
      (!hoop.value||d.hoop===hoop.value) && (!favorites.classList.contains('active')||d.favorite));
  }
  function render(resetScroll=false){
    const y=resetScroll?0:scroller.scrollTop;
    const filtered=matches();
    $('backupDesigns').hidden=!items.length;
    if(sort.value==='name')filtered.sort((a,b)=>a.name.localeCompare(b.name,undefined,{numeric:true,sensitivity:'base'}));
    const pages=Math.ceil(filtered.length/perPage);
    page=clamp(page,0,Math.max(0,pages-1));
    const cards=filtered.slice(page*perPage,(page+1)*perPage);
    const count=(filtered.length!==items.length?fmt(filtered.length)+' of ':'')+fmt(items.length);
    $('catalogueCount').textContent=count+(items.length===1?' design':' designs')+' · On this device';
    $('catalogueTools').hidden=!items.length;
    $('designCards').innerHTML=cards.map(card).join('');
    $('libraryEmpty').hidden=!!cards.length;
    if(!cards.length){
      $('libraryEmpty').querySelector('h3').textContent=items.length?'No matching designs':'Keep your designs together';
      $('libraryEmpty').querySelector('p').textContent=items.length?'Try another name or change the filters.':
        'Choose Import to add .loom projects or restore a .loombook backup. Save current keeps the design on your hoop here.';
      $('clearFilters').hidden=!items.length;
    }
    $('libraryPages').hidden=pages<=1;
    $('olderPage').disabled=page===0;
    $('newerPage').disabled=page>=pages-1;
    $('pageCount').textContent=(page+1)+' / '+pages;
    const keys=cards.map(d=>d.key);
    revision++;
    images=Object.fromEntries(keys.filter(k=>images[k]).map(k=>[k,images[k]]));
    placeImages();
    const missing=keys.filter(k=>!images[k]);
    if(missing.length)send('catalogue',{action:'thumbs',keys:missing,revision});
    scroller.scrollTop=y;
    if(focusKey){
      (panel.querySelector('[data-'+focusKey+']') || $('closeLibrary')).focus({preventScroll:true});
      focusKey='';
    }
  }
  function changed(){page=0;notice('');render(true);}
  search.oninput=hoop.onchange=sort.onchange=changed;
  favorites.onclick=()=>{active(favorites,!favorites.classList.contains('active'));changed();};
  $('clearFilters').onclick=()=>{reset();changed();};
  for(const [id,by] of [['olderPage',-1],['newerPage',1]])$(id).onclick=()=>{
    page+=by;render(true);panel.querySelector('[data-open]')?.focus({preventScroll:true});
  };
  $('automaticDesigns').onchange=ev=>request('automatic',{enabled:ev.target.checked});
  $('importDesigns').onclick=()=>request('import');
  $('backupDesigns').onclick=()=>{
    if(!items.length||pending)return;
    const scopes=[['Entire catalogue',items]], filtered=matches(), starred=items.filter(d=>d.favorite);
    if(filtered.length && filtered.length<items.length)scopes.push(['Current results',filtered]);
    if(starred.length && starred.length<items.length && (filtered.length!==starred.length||!filtered.every(d=>d.favorite)))scopes.push(['Favorites',starred]);
    $('actionTitle').textContent='Back up designs';
    $('actionBody').innerHTML=
      '<p>Save editable designs, names and favorites in one .loombook file. To restore on any device, open Catalogue and choose Import. Existing copies stay as they are.</p>'+
      '<label>Include<select id="backupScope">'+scopes.map(([title,list],i)=>'<option value="'+i+'">'+title+' · '+fmt(list.length)+'</option>').join('')+'</select></label>'+
      '<p role="status" id="backupDetails"></p><div class="designButtons"><button class="outline" id="backDesign">Cancel</button><button id="saveBook" class="primary">Choose location</button></div>';
    const scope=$('backupScope'), save=$('saveBook'), details=$('backupDetails');
    scope.onchange=()=>{
      const list=scopes[scope.selectedIndex][1], bytes=list.reduce((sum,d)=>sum+d.bytes+128,12);
      save.disabled=bytes>512*1024*1024||list.length>5000;
      details.classList.toggle('invalidName',save.disabled);
      details.textContent=save.disabled?'Up to 5,000 designs and 512 MB per file. Filter the catalogue to choose fewer designs.':
        'About '+(bytes<1048576?Math.ceil(bytes/1024)+' KB':fixed(bytes/1048576,1)+' MB')+' · Includes original artwork. Keep the file private.';
    };
    scope.onchange();
    $('backDesign').onclick=()=>form.close();
    save.onclick=()=>{
      const keys=scopes[scope.selectedIndex][1].map(d=>d.key);
      form.close();
      request('backup',{keys});
    };
    form.showModal();
    scope.focus();
  };
  function editCard(mode,item){
    const creating=mode==='add',removing=mode==='remove',menu=mode==='options';
    const title=item?.name || $('filename').textContent.replace(/^Sample · /,'').replace(/\.[^.]+$/,'').slice(0,80);
    $('actionTitle').textContent=menu?title:removing?'Remove this copy?':creating?'Save to catalogue':'Rename design';
    const help=creating?'Keep the current artwork, threads and stitch settings on this device. Use Save project for a separate .loom backup.':
      removing?'“'+title+'” will be removed from this device’s catalogue. This cannot be undone. External files will stay unchanged.':'Only the catalogue name will change.';
    $('actionBody').innerHTML=menu?
      '<p>'+e(new Date(item.modified).toLocaleString())+' · Hoop '+item.hoop+'</p>'+
      '<div class="designButtons"><button id="deleteCopy" class="danger">Remove</button><button class="outline" id="renameCopy">Rename</button></div>':
      (removing?'':'<label>Design name<input id="designName" type="text" maxlength="80" autocomplete="off" aria-describedby="nameHint"></label><p class="invalidName" role="alert" id="nameHint" hidden>Remove file separators, special characters or the final dot.</p>')+
      '<p>'+e(help)+'</p><div class="designButtons"><button class="outline" id="backDesign">Cancel</button>'+
      '<button id="confirmDesign" class="'+(removing?'danger':'primary')+'">'+(creating?'Save copy':removing?'Remove copy':'Rename')+'</button></div>';
    if(!form.open)form.showModal();
    if(menu){
      $('deleteCopy').onclick=()=>editCard('remove',item);
      $('renameCopy').onclick=()=>editCard('rename',item);
      return;
    }
    $('backDesign').onclick=()=>form.close();
    const input=$('designName'),confirm=$('confirmDesign');
    if(input){
      input.value=creating?title.replace(/[\\/:*?"<>|]/g,'_').replace(/\.+$/,''):title;
      input.oninput=()=>{
        const value=input.value.trim();
        const invalid=/[\\/:*?"<>|\x00-\x1f]|\.$/.test(value);
        $('nameHint').hidden=!invalid;
        input.setAttribute('aria-invalid',String(invalid));
        confirm.disabled=!value||invalid;
      };
      input.onkeydown=ev=>{if(ev.key==='Enter'&&!ev.isComposing){ev.preventDefault();confirm.click();}};
      input.oninput();input.focus();input.select();
    }else $('backDesign').focus();
    confirm.onclick=()=>{
      const name=input?.value.trim();
      form.close();
      request(mode,creating?{name,settings}:removing?{key:item.key}:{key:item.key,name});
    };
  }
  $('saveDesign').onclick=()=>editCard('add');
  $('designCards').onclick=ev=>{
    const button=ev.target.closest('button');
    if(!button||pending)return;
    const {open,star,options}=button.dataset;
    const key=open||star||options;
    const item=items.find(d=>d.key===key);
    if(!item)return;
    if(options)editCard('options',item);
    else if(star){focusKey='star="'+key+'"';request('favorite',{key,value:!item.favorite});}
    else request('open',{key});
  };
  function receive(m){
    if(m.type==='catalogueThumbs'){
      if(panel.open&&m.revision===revision){Object.assign(images,m.images);placeImages();}
      return true;
    }
    if(!panel.open)return false;
    if(m.type==='image'){dismiss();return false;}
    if(m.type==='catalogue'||(pending&&(m.type==='cancel'||(m.type==='error'&&m.id==null)))){
      const mode=pending;
      unlock();setBusy(false);
      if(m.type==='catalogue'){
        items=m.items;automatic=m.automatic;
        if(mode==='add'||mode==='import')reset();
        render(mode==='list'||mode==='add'||mode==='import');
        const warning=m.unavailable?m.unavailable+' unreadable copies. Import the original .loom files again.':'';
        notice([m.message,warning].filter(Boolean).join(' · '),!!warning);
      }else notice(m.message||'',m.type==='error');
      $('automaticDesigns').checked=automatic;
      return true;
    }
    return false;
  }
  $('catalogue').onclick=show;
  return {show,back,receive};
})();

send('ready');
})();
