import {setInstallLanguage} from './pwa.js';
import {setCacheLanguage, prepareGameCache, markGameStarted, consumeCacheResume} from './game-cache.js';
const copy = {
  en: {name:'The Ashen Reliquary', intro:'Three seals, a keeper of ash, a drowned bastion. Choose who walks into the dark.', start:'Begin journey', resume:'Continue', hero:(name,level)=>`${name} · Level ${level}`, loading:'Preparing…', ready:'', resources:'', engine:'Starting the game…', world:'Preparing the menu…', error:'Unable to start. Check your connection and try again.', retry:'Retry', gpu:'This browser cannot run the game yet. Try a current Chrome or Edge.', lost:'The picture is gone', lostCopy:'The browser has taken it away, as it does with pages that wait in the background. Open the game again: your hero is where you left them, half a minute back at most.', lostAgain:'Open again', wechat:'The game does not run inside WeChat. Tap “…” at the top right and choose “Open in Browser”.', download:(a,b)=>`Loading · ${a}${b ? ' / '+b : ''} MB`},
  'zh-CN': {name:'灰烬圣匣', intro:'三道封印，一位灰烬守护者，一座沉没的堡垒。选好英雄，走进黑暗。', start:'开始旅程', resume:'继续', hero:(name,level)=>`${name} · ${level} 级`, loading:'准备中…', ready:'', resources:'', engine:'正在启动游戏…', world:'正在准备主菜单…', error:'启动失败，请检查网络后重试。', retry:'重试', gpu:'这个浏览器还不能运行本游戏，请换用新版的 Chrome 或 Edge。', lost:'画面中断了', lostCopy:'浏览器收回了画面，页面在后台放久了就会这样。重新打开就能接着走，最多退回半分钟。', lostAgain:'重新打开', wechat:'在微信里还玩不了：请点右上角的“…”，选“在浏览器打开”。', download:(a,b)=>`正在载入 · ${a}${b ? ' / '+b : ''} MB`},
};
const spoken=/^zh/i.test(navigator.language||'')?'zh-CN':'en';
let language=spoken, phase='ready', busy=false, engineStarted=false, received=0, total=0;
try { language=new URLSearchParams(location.search).get('lang') || localStorage.getItem('open-arpg-language') || spoken; } catch {}
if (!copy[language]) language=spoken;
// The heroes and their names, as in assets/data/classes.ron.
const heroes={
  Warden:{en:'Ashbound Warden','zh-CN':'灰誓卫士'},
  Stalker:{en:'Boneshot Stalker','zh-CN':'骨弦游猎'},
  Embercaller:{en:'Embercaller','zh-CN':'烬语者'},
  Soulbinder:{en:'Soulbinder','zh-CN':'缚魂使'},
};
// Who played last, out of what the game has written down (src/record.rs).
function lastHero() {
  let last;
  for (const id of Object.keys(heroes)) {
    let book;
    try {book=localStorage.getItem(`bevy-open-arpg/${id.toLowerCase()}`);} catch {}
    const level=book?.match(/growth:\(level:(\d+)/)?.[1], order=Number(book?.match(/,order:(\d+)\)$/)?.[1]);
    if (level && !(last?.order>order)) last={id,level,order};
  }
  return last;
}
function render() {
  const t=copy[language];
  document.documentElement.lang=language;
  document.title=`${t.name} · Open ARPG`;
  document.querySelector('h1').textContent=t.name;
  document.querySelector('#intro').textContent=t.intro;
  document.querySelector('#status').textContent=phase==='download' ? t.download((received/1048576).toFixed(1),total ? (total/1048576).toFixed(1):'') : t[phase];
  document.querySelector('#at-work').hidden=!['download','engine','world'].includes(phase);
  document.querySelector('#lost-title').textContent=t.lost;
  document.querySelector('#lost-copy').textContent=t.lostCopy;
  document.querySelector('#lost-again').textContent=t.lostAgain;
  const hero=busy || phase==='error' ? undefined : lastHero();
  document.querySelector('#start-label').textContent=busy?t.loading:phase==='error'?t.retry:hero?t.resume:t.start;
  document.querySelector('#start-hero').textContent=hero?t.hero(heroes[hero.id][language],hero.level):'';
  for (const button of document.querySelectorAll('[data-language]')) button.setAttribute('aria-pressed',String(button.dataset.language===language));
  setInstallLanguage(language); setCacheLanguage(language);
}
window.arpgSetLanguage=value=>{
  language=copy[value]?value:'en';
  try {localStorage.setItem('open-arpg-language',language);} catch {}
  render();
};
for (const button of document.querySelectorAll('[data-language]')) button.addEventListener('click',()=>window.arpgSetLanguage(button.dataset.language));
async function downloadEngine(buildId) {
  if (typeof DecompressionStream!=='function') return undefined;
  const response=await fetch(`./pkg/bevy_open_arpg_bg.wasm.gz?v=${buildId}`);
  if (!response.ok || !response.body) throw Error('Engine download failed');
  total=Number(response.headers.get('content-length')||0);received=0;phase='download';render();
  const progress=new TransformStream({transform(chunk,controller){received+=chunk.byteLength;render();controller.enqueue(chunk);}});
  return new Response(response.body.pipeThrough(progress).pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
}
// Now and then a browser takes the graphics away from a page, above all from one that waited in the background of a
// phone. The game cannot draw after that.
function watchPicture() {
  const lost=document.querySelector('#lost'), requestDevice=window.GPUAdapter?.prototype.requestDevice;
  if (!requestDevice) return;
  GPUAdapter.prototype.requestDevice=async function(...wishes) {
    const device=await requestDevice.apply(this,wishes);
    void device.lost.then(({reason})=>{if (reason!=='destroyed') lost.showModal();});
    return device;
  };
  lost.addEventListener('cancel',event=>event.preventDefault());
  document.querySelector('#lost-again').addEventListener('click',()=>location.reload());
}
export function boot(buildId) {
  watchPicture();
  window.arpgAssetFailure=()=>{
    window.arpgLoadError=true;
    phase='error';busy=false;
    document.querySelector('#start').disabled=false;
    document.querySelector('#loading').hidden=false;
    document.body.classList.remove('playing');
    render();
  };
  render();
  const start=document.querySelector('#start');
  start.addEventListener('click',async()=>{
    if (busy) return;
    if (engineStarted) { location.reload(); return; }
    busy=true;start.disabled=true;phase='resources';render();
    try {
      const adapter=await navigator.gpu?.requestAdapter();
      if (!adapter) {phase=/MicroMessenger/.test(navigator.userAgent)?'wechat':'gpu';return;}
      await prepareGameCache();
      const {default:init}=await import(`./pkg/bevy_open_arpg.js?v=${buildId}`);
      const bytes=await downloadEngine(buildId);phase='engine';render();
      engineStarted=true;
      try {await init({module_or_path:bytes || `./pkg/bevy_open_arpg_bg.wasm?v=${buildId}`});}
      catch(error){if (!String(error).includes('Using exceptions for control flow'))throw error;}
      phase='world';render();
      // Runtime reports the real asset/state boundary. No elapsed-time bypass.
      await new Promise((resolve,reject)=>{
        const timer=setInterval(()=>{
          if (window.arpgLoadError) {clearInterval(timer);reject(Error('Menu assets failed to decode'));return;}
          if (window.arpgViewState==='menu' || window.arpgViewState==='game') {clearInterval(timer);resolve();}
        },100);
      });
      markGameStarted();document.body.classList.add('playing');document.querySelector('#loading').hidden=true;
      document.querySelector('#bevy-canvas').focus();
    } catch(error){console.error(error);phase='error';}
    finally {busy=false;start.disabled=false;render();}
  });
  // Before anything has been chosen, the keyboard means the one large button.
  addEventListener('keydown',event=>{
    const free=document.activeElement===document.body && !document.body.classList.contains('playing');
    if (free && event.key==='Enter' && !event.repeat) start.click();
  });
  if(consumeCacheResume())start.click();
}
