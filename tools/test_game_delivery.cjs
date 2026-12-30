// Plays the built web/ in a real browser: a first visit on a desk, up to the play with the keys alone, then one on a
// phone without a connection.
//
//   CHROMIUM_EXECUTABLE_PATH=/path/to/chrome node tools/test_game_delivery.cjs [out dir]
//
// Needs `playwright` and a graphics card that Chrome can draw WebGPU with; a picture that is
// one flat colour fails the test. Pictures, a list of requests and all that the console said are
// written to the out dir.
// WEB=<dir> plays a build that lies somewhere else.
const {chromium} = require('playwright');
const assert = require('node:assert/strict'), fs = require('node:fs/promises'), http = require('node:http');
const os = require('node:os'), path = require('node:path');

const WEB = path.resolve(process.env.WEB ?? path.join(__dirname, '../web')), OUT = path.resolve(process.argv[2] ?? 'target/game-delivery');
const DESK = {width: 1280, height: 720}, LYING = {width: 844, height: 390}, UPRIGHT = {width: 390, height: 844};
const PATIENCE = {timeout: 240_000, polling: 100};
const TYPES = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.webp': 'image/webp', '.svg': 'image/svg+xml'};
// All that Chrome is started with: with Playwright's own flags it finds no graphics card.
const FLAGS = [
  '--headless=new', '--remote-debugging-pipe', '--no-first-run', '--no-sandbox', '--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-gpu',
  '--enable-features=Vulkan,UseSkiaRenderer,WebGPU', '--use-angle=vulkan', '--disable-gpu-watchdog', '--mute-audio', '--hide-scrollbars',
  '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling',
];

const asked = [], faults = [], told = [];

async function serve() {
  const server = http.createServer(async (request, response) => {
    const name = decodeURIComponent(new URL(request.url, 'http://host').pathname).replace(/\/$/, '/index.html');
    const content = await fs.readFile(path.join(WEB, path.normalize(name))).catch(() => null);
    asked.push({name, status: content ? 200 : 404, bytes: content?.length ?? 0});
    response.writeHead(content ? 200 : 404, {'Content-Type': TYPES[path.extname(name)] ?? 'application/octet-stream'}).end(content);
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  return {url: `http://127.0.0.1:${server.address().port}/`, close: () => server.close()};
}

/** Takes a picture; there has to be something in it. Returns a small copy. */
async function picture(page, name) {
  const image = await page.screenshot({path: path.join(OUT, name + '.jpg'), type: 'jpeg', quality: 84, timeout: 90_000});
  const pixels = await page.evaluate(async data => {
    const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(data), c => c.charCodeAt(0))])), side = 64;
    const paper = new OffscreenCanvas(side, side).getContext('2d');
    paper.drawImage(bitmap, 0, 0, side, side);
    return [...paper.getImageData(0, 0, side, side).data];
  }, image.toString('base64'));
  const shades = new Set();
  for (let i = 0; i < pixels.length; i += 4) shades.add([pixels[i], pixels[i + 1], pixels[i + 2]].map(c => c >> 3).join());
  assert(shades.size > 24, `${name}: nothing is drawn (${shades.size} shades)`);
  return pixels;
}

/** Whether something large has come up between two pictures: fire and fog alone change them by 1 to 3 of 255. */
const opened = (before, after, name) => {
  const change = before.reduce((sum, value, i) => sum + Math.abs(value - after[i]), 0) / before.length;
  assert(change > 8, `${name}: nothing has opened (the picture changed by ${change.toFixed(1)})`);
};

const shows = (page, state) => page.waitForFunction(state => window.arpgViewState === state, state, PATIENCE);
const tells = (page, words) => page.waitForFunction(words => document.querySelector('#cache-status').textContent.match(words), words, PATIENCE);
const at = (page, x, y) => ({x: page.viewportSize().width * x, y: page.viewportSize().height * y});
const passed = what => { console.log('ok  ', what); assert.deepEqual(faults, []); };

/** A tap, or a pull that then rests for a while. What rests on a button only asks what it does. */
async function finger(page, from, to = from, ms = 90) {
  const session = await page.context().newCDPSession(page);
  const send = (type, ...touchPoints) => session.send('Input.dispatchTouchEvent', {type, touchPoints});
  await send('touchStart', {...from, id: 1});
  for (let k = 1; k <= 5 && to !== from; k++) {
    await page.waitForTimeout(40);
    await send('touchMove', {x: from.x + (to.x - from.x) * k / 5, y: from.y + (to.y - from.y) * k / 5, id: 1});
  }
  await page.waitForTimeout(ms);
  await send('touchEnd');
  await session.detach();
}

/** Milliseconds between two pictures while the game goes on. */
async function pace(page, seconds) {
  const times = await page.evaluate(ms => new Promise(done => {
    const beats = [], beat = now => {
      beats.push(now);
      if (now - beats[0] < ms) requestAnimationFrame(beat);
      else done(beats.slice(1).map((time, i) => time - beats[i]));
    };
    requestAnimationFrame(beat);
  }), seconds * 1000);
  times.sort((a, b) => a - b);
  const share = part => times[Math.floor((times.length - 1) * part)].toFixed(1);
  return `middle ${share(0.5)} ms, one in ten ${share(0.9)} ms, worst ${share(1)} ms`;
}

/** Keeps hold of the program's memory. It never shrinks: its size is its peak. */
const watchMemory = () => {
  for (const name of ['instantiate', 'instantiateStreaming']) {
    const own = WebAssembly[name];
    WebAssembly[name] = async (...given) => {
      const made = await own.apply(WebAssembly, given);
      window.programMemory = (made.instance ?? made).exports.memory;
      return made;
    };
  }
};
const weight = async page => `${(await page.evaluate(() => window.programMemory.buffer.byteLength) / 1e6).toFixed(0)} MB of memory`;

async function firstVisit(page, url) {
  await page.goto(url);
  await page.locator('#start').waitFor();
  await tells(page, '^先下载 \\d+ MB 就能进入');
  await picture(page, 'desk-1-page');
  await page.locator('#start').click();
  await shows(page, 'menu');
  await page.locator('#loading').waitFor({state: 'hidden'});
  await page.waitForTimeout(2500);
  await picture(page, 'desk-2-title');
  const loaded = asked.reduce((sum, own) => sum + own.bytes, 0);
  passed(`the title is there after ${(loaded / 1e6).toFixed(1)} MB, with ${await weight(page)}`);

  // Nothing but the keys: a new hero, the third of the four, and on.
  const press = async key => { await page.keyboard.press(key, {delay: 80}); await page.waitForTimeout(1000); };
  await press('Enter');
  await press('ArrowRight');
  await press('ArrowRight');
  await picture(page, 'desk-3-heroes');
  await press('Enter');
  await page.waitForFunction(() => window.arpgChapterDownload?.status === 'ready' || document.activeElement.id === 'downloads-confirm', null, PATIENCE);
  if (await page.locator('#downloads-confirm').isVisible()) {
    await picture(page, 'desk-4-pack');
    await page.keyboard.press('Enter');
  }
  await shows(page, 'game');
  passed(`the first chapter is there after ${(asked.reduce((sum, own) => sum + own.bytes, 0) / 1e6).toFixed(1)} MB`);
  await page.waitForTimeout(6000);
  await picture(page, 'desk-5-camp');

  for (const [key, ms] of [['KeyW', 2500], ['KeyD', 600], ['KeyW', 2500]]) await page.keyboard.press(key, {delay: ms});
  await page.mouse.move(700, 300);
  await page.keyboard.press('KeyQ', {delay: 80});
  await page.waitForTimeout(400);
  const road = await picture(page, 'desk-6-road');
  passed('frames on the road: ' + await pace(page, 6) + ', ' + await weight(page));
  for (const [key, name] of [['KeyI', 'hero'], ['KeyK', 'skills'], ['KeyJ', 'journal']]) {
    await page.keyboard.press(key, {delay: 80});
    await page.waitForTimeout(1500);
    opened(road, await picture(page, 'desk-7-' + name), name);
    await page.keyboard.press('Escape', {delay: 80});
    await page.waitForTimeout(600);
  }
  passed('a hero sets out, walks, strikes and opens the pages');
}

async function nextVisit(page, url) {
  await page.goto(url);
  await page.locator('#start').waitFor();
  await tells(page, '^已经全部下载');
  await picture(page, 'phone-1-page');
  await page.locator('#start').tap();
  await shows(page, 'menu');
  await page.waitForTimeout(2500);
  await picture(page, 'phone-2-title');
  await finger(page, at(page, 0.11, 0.52));
  await shows(page, 'game');
  await page.waitForTimeout(5000);
  await picture(page, 'phone-3-camp');
  await finger(page, at(page, 0.15, 0.72), at(page, 0.19, 0.50), 2500);
  const road = await picture(page, 'phone-4-road');
  passed('frames on the phone: ' + await pace(page, 4) + ', ' + await weight(page));
  await finger(page, at(page, 0.697, 0.075));
  await page.waitForTimeout(1500);
  opened(road, await picture(page, 'phone-5-hero'), 'hero');
  await finger(page, at(page, 0.963, 0.07));
  await page.setViewportSize(UPRIGHT);
  await page.waitForTimeout(2500);
  await picture(page, 'phone-6-upright');
  passed('the saved journey goes on without a connection, under a finger');
}

(async () => {
  await fs.rm(OUT, {recursive: true, force: true});
  await fs.mkdir(OUT, {recursive: true});
  const site = await serve(), profile = await fs.mkdtemp(path.join(os.tmpdir(), 'arpg-delivery-'));
  const visit = async (phone, play) => {
    const size = phone ? LYING : DESK;
    const context = await chromium.launchPersistentContext(profile, {
      executablePath: process.env.CHROMIUM_EXECUTABLE_PATH, ignoreDefaultArgs: true, locale: 'zh-CN',
      args: [...FLAGS, `--user-data-dir=${profile}`, `--window-size=${size.width},${size.height}`, 'about:blank'],
      viewport: size, hasTouch: phone, isMobile: phone,
    });
    const page = await context.newPage();
    await page.addInitScript(watchMemory);
    page.on('pageerror', error => { if (!/Using exceptions for control flow/.test(error.message)) faults.push(error.message); });
    page.on('console', message => {
      told.push(`${message.type()}: ${message.text()}`);
      if (/panicked|ERROR|error: |WGSL/.test(message.text())) faults.push(message.text().slice(0, 1500));
    });
    try {
      await context.setOffline(phone);
      await play(page, site.url);
    } catch (error) {
      await page.screenshot({path: path.join(OUT, 'failure.jpg'), type: 'jpeg', timeout: 30_000}).catch(() => {});
      throw error;
    } finally { await context.close(); }
  };
  try {
    await visit(false, firstVisit);
    await visit(true, nextVisit);
    assert.deepEqual(asked.filter(({status}) => status !== 200), []);
  } finally {
    site.close();
    await fs.writeFile(path.join(OUT, 'requests.json'), JSON.stringify({faults, asked}, null, 1));
    await fs.writeFile(path.join(OUT, 'console.log'), told.join('\n'));
    await fs.rm(profile, {recursive: true, force: true});
  }
  assert.deepEqual(faults, []);
  console.log('PASS');
})().catch(error => { console.error(error); console.error('faults:', faults); process.exitCode = 1; });
