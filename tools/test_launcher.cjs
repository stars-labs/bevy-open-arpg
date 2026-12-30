// Launcher acceptance with real HTTP/SW and a deliberately held engine fixture.
// This is not a substitute for actual WebGPU gameplay acceptance.
const {chromium}=require('playwright');
const fs=require('node:fs/promises'),path=require('node:path'),os=require('node:os'),http=require('node:http');
const assert=require('node:assert/strict');
const {spawnSync}=require('node:child_process');
const {gzipSync}=require('node:zlib');
(async()=>{
 const root=path.resolve(__dirname,'..'),dir=await fs.mkdtemp(path.join(os.tmpdir(),'arpg-launcher-'));
 const output=path.join(root,'target/launcher-tests');await fs.mkdir(output,{recursive:true});
 for(const file of ['index.html','styles.css','launcher.js','game-cache.js','game-cache.css','downloads.js','pwa.js','pwa.css','manifest.webmanifest'])await fs.copyFile(path.join(root,'web',file),path.join(dir,file));
 await fs.cp(path.join(root,'web/icons'),path.join(dir,'icons'),{recursive:true});
 await fs.mkdir(path.join(dir,'pkg'));await fs.mkdir(path.join(dir,'assets/models'),{recursive:true});
 await fs.writeFile(path.join(dir,'assets/models/enemy.glb'),'fixture-battle');
 await fs.writeFile(path.join(dir,'pkg/bevy_open_arpg_bg.wasm'),'fixture-engine');
 await fs.writeFile(path.join(dir,'pkg/bevy_open_arpg_bg.wasm.gz'),gzipSync('fixture-engine'));
 await fs.writeFile(path.join(dir,'pkg/bevy_open_arpg.js'),`export default async function(){window.fixtureStarted=true;window.finishFixture=()=>{window.arpgViewState='menu';};}`);
 const generated=spawnSync('python3',['tools/generate_web_manifest.py',dir,'--revision','fixture','--template','tools/sw-template.js'],{cwd:root,encoding:'utf8'});assert.equal(generated.status,0,generated.stderr);
 const requests=[];
 // The pack of the chapters is held up until the trial lets it through.
 let through,pack=new Promise(done=>{through=done;});
 const server=http.createServer(async(req,res)=>{
  const file=decodeURIComponent(new URL(req.url,'http://localhost').pathname).replace(/^\//,'')||'index.html';requests.push(file);
  if(file.includes('enemy.glb'))await pack;
  try{const data=await fs.readFile(path.join(dir,file));res.setHeader('Content-Type',file.endsWith('.js')?'text/javascript':file.endsWith('.css')?'text/css':file.endsWith('.html')?'text/html':'application/octet-stream');res.end(data);}catch{res.writeHead(404);res.end();}
 });await new Promise(r=>server.listen(0,'127.0.0.1',r));
 const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_EXECUTABLE_PATH,args:['--no-sandbox']});
 try{
  const context=await browser.newContext({viewport:{width:667,height:375},hasTouch:true});
  await context.addInitScript(()=>{
   window.GPUAdapter=class {async requestDevice(){return {lost:new Promise(tell=>{window.takeThePicture=tell;})};}};
   Object.defineProperty(navigator,'gpu',{value:{requestAdapter:async()=>new GPUAdapter()},configurable:true});
  });
  const page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await page.locator('[data-language="zh-CN"]').click();assert.equal(await page.locator('#start').textContent(),'开始旅程');
  await page.reload();assert.equal(await page.locator('#start').textContent(),'开始旅程');
  await page.waitForFunction(()=>document.querySelector('#cache-status').textContent==='共需下载 1 MB：先下载 1 MB 就能进入，其余的在你看标题、选英雄时继续下载。');
  assert.equal(await page.locator('#status').textContent(),'');
  // Two heroes were played; the one who was written down last goes on.
  await page.evaluate(()=>{
   localStorage.setItem('bevy-open-arpg/warden','(edition:1,class:Warden,growth:(level:12,experience:40),time:900.5,order:7)');
   localStorage.setItem('bevy-open-arpg/soulbinder','(edition:1,class:Soulbinder,growth:(level:3,experience:2),time:9.5,order:4)');
  });
  await page.reload();assert.equal(await page.locator('#start').innerText(),'继续\n灰誓卫士 · 12 级');
  await page.locator('[data-language="en"]').click();assert.equal(await page.locator('#start').innerText(),'Continue\nAshbound Warden · Level 12');
  await page.screenshot({path:path.join(output,'landscape-continue.png')});
  await page.locator('[data-language="zh-CN"]').click();
  await page.waitForFunction(()=>document.querySelector('#cache-status').textContent.startsWith('共需下载'));
  await page.evaluate(()=>document.activeElement.blur());
  await page.keyboard.press('Enter');await page.waitForFunction(()=>window.fixtureStarted);
  assert(await page.locator('#loading').isVisible());
  await page.locator('[data-language="en"]').click();assert.equal(await page.locator('#status').textContent(),'Preparing the menu…');
  // What shows that it works keeps moving while the engine has the page's only thread.
  assert(await page.locator('#at-work').isVisible());
  assert.deepEqual(await page.evaluate(()=>{const [pass]=document.querySelector('#at-work').getAnimations({subtree:true});return [pass.playState,...new Set(pass.effect.getKeyframes().flatMap(key=>Object.keys(key)))].filter(key=>!['offset','computedOffset','easing','composite'].includes(key));}),['running','transform']);
  assert(!requests.some(p=>p.includes('enemy.glb')),'the pack comes after the title, not before it');
  await page.screenshot({path:path.join(output,'landscape-waiting.png')});
  await page.evaluate(()=>window.finishFixture());await page.locator('#loading').waitFor({state:'hidden'});
  const stands=id=>page.waitForFunction(id=>document.activeElement.id===id,id);
  // From the title on it comes by itself, and says so at the edge. Who sets out meanwhile sees how far it is and is
  // not asked again.
  await page.waitForFunction(()=>/^Downloading the world · 0 KB \/ 1 KB$/.test(document.querySelector('#pack-strip').textContent));
  await page.locator('#pack-strip').waitFor({state:'visible'});await page.screenshot({path:path.join(output,'landscape-strip.png')});
  assert(requests.some(p=>p.includes('enemy.glb')));assert.notEqual(await page.evaluate(()=>window.arpgPackReady),true);
  await page.evaluate(()=>window.arpgPrepareChapter(0));await page.locator('#downloads-meter').waitFor({state:'visible'});
  assert(await page.locator('#downloads-confirm').isDisabled());assert(await page.locator('#pack-strip').isHidden());
  await page.screenshot({path:path.join(output,'landscape-waits.png')});
  await page.keyboard.press('Escape');assert.equal(await page.evaluate(()=>window.arpgChapterDownload.status),'cancelled');
  // Who has stopped it is asked before it starts again.
  await page.evaluate(()=>window.arpgPrepareChapter(0));await page.locator('#downloads-dialog').waitFor({state:'visible'});
  await stands('downloads-confirm');await page.screenshot({path:path.join(output,'landscape-question.png')});
  await page.keyboard.press('ArrowRight');await stands('downloads-close');await page.keyboard.press('ArrowRight');await stands('downloads-confirm');
  await page.keyboard.press('ArrowLeft');await page.keyboard.press('Enter');assert.equal(await page.evaluate(()=>window.arpgChapterDownload.status),'cancelled');
  await page.evaluate(()=>window.arpgPrepareChapter(0));await stands('downloads-confirm');
  await page.keyboard.press('Enter');await page.keyboard.press('Enter');through();
  await page.waitForFunction(()=>window.arpgChapterDownload.status==='ready');
  assert.equal(await page.evaluate(()=>window.arpgPackReady),true);assert(!await page.locator('#downloads-dialog').isVisible());
  await page.evaluate(()=>{window.asked=0;document.querySelector('#downloads-dialog').addEventListener('focusin',()=>{window.asked++;});window.arpgPrepareChapter(1);});
  await page.waitForFunction(()=>window.arpgChapterDownload.stage===1 && window.arpgChapterDownload.status==='ready');
  assert.equal(await page.evaluate(()=>window.asked),0,'the second chapter needs no question');
  await page.evaluate(()=>window.arpgAssetFailure());assert(await page.locator('#loading').isVisible());assert.equal(await page.locator('#start').textContent(),'Retry');
  await page.setViewportSize({width:390,height:844});await page.screenshot({path:path.join(output,'portrait-retry.png')});
  await page.evaluate(async()=>{await new GPUAdapter().requestDevice();window.takeThePicture({reason:'unknown'});});
  await page.locator('#lost').waitFor({state:'visible'});await stands('lost-again');await page.screenshot({path:path.join(output,'portrait-lost.png')});
  await Promise.all([page.waitForEvent('load'),page.locator('#lost-again').click()]);assert(!await page.locator('#lost').isVisible());assert.equal(await page.locator('#start-label').textContent(),'Continue');
  assert.deepEqual(errors,[]);
  await fs.writeFile(path.join(output,'result.json'),JSON.stringify({passed:['prelaunch language persistence','the size of the download is told before','the hero of the last journey stands on the button','language during initialization','a sign of work that no busy page can stop','real readiness gate','the pack comes in the background from the title on','whoever sets out sees how far it is and can stop it','arrows and Enter cancel and accept the chapter','another chapter asks nothing','decode failure recovery UI','a picture that was taken away can be opened again'],requests},null,2));
  console.log('PASS 12 launcher scenarios (fixture engine, actual HTTP/Service Worker)');
 }finally{await browser.close();await new Promise(r=>server.close(r));await fs.rm(dir,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
