// The pack of the chapters comes in the background from the title on; whoever sets out before it is there sees how far
// it is. Everything for offline play is managed from the settings.
export function createDownloadUI({worker, request, language}) {
  const dialog = document.createElement('dialog');
  dialog.id = 'downloads-dialog';
  dialog.setAttribute('aria-labelledby', 'downloads-title');
  dialog.tabIndex = -1;
  dialog.innerHTML = `<h2 id="downloads-title"></h2><p id="downloads-summary" aria-live="polite"></p><progress id="downloads-meter" hidden></progress><div id="downloads-groups"></div><p id="downloads-note"></p><div class="downloads-actions"><button id="downloads-confirm" type="button"></button><button id="downloads-remove" type="button"></button><button id="downloads-close" type="button"></button></div>`;
  const strip = document.createElement('p');
  strip.id = 'pack-strip'; strip.hidden = true;
  document.body.append(dialog, strip);
  window.arpgDownloadsOpen = false;
  dialog.addEventListener('close', () => { window.arpgDownloadsOpen = false; render(); });
  const title = dialog.querySelector('h2'), summary = dialog.querySelector('#downloads-summary');
  const meter = dialog.querySelector('progress'), groups = dialog.querySelector('#downloads-groups');
  const note = dialog.querySelector('#downloads-note'), confirm = dialog.querySelector('#downloads-confirm');
  const remove = dialog.querySelector('#downloads-remove'), close = dialog.querySelector('#downloads-close');
  const text = {
    en: {chapter: 'Prepare expedition', manage: 'Downloads & offline play', checking: 'Checking saved resources…',
      size: n => `${n} to download`, ready: 'These resources are saved and ready to play offline.',
      shared: 'Places, people, enemies and sounds for both chapters. This is needed only once.',
      optional: 'Download everything for offline play. Saved files are reused; only missing content is fetched.',
      strip: (a,b) => `Downloading the world · ${a} / ${b}`,
      progress: (a,b) => `Saving resources · ${a} / ${b}`, error: 'Download incomplete. Check your connection and free storage, then retry. Saved files will be reused.',
      unavailable: 'Offline storage is unavailable. This expedition will load online.',
      online: 'Continue online', download: 'Download & play', all: 'Download all for offline play', retry: 'Retry download',
      close: 'Back', cancel: 'Cancel download', clear: 'Remove downloaded extras',
      protected: 'Resources in an open expedition cannot be removed. Close other game windows and return to the chapter menu first.',
      removed: 'Extra downloads removed. Your progress and launcher are safe.',
      core: 'Launcher & shared interface', combat: 'Pack of both chapters', optionalGroup: 'Credits & supporting files',
      saved: 'Saved', missing: 'Not downloaded', used: n => `Saved content: ${n}`},
    'zh-CN': {chapter: '准备远征', manage: '下载与离线游玩', checking: '正在检查已保存的资源…',
      size: n => `需要下载 ${n}`, ready: '资源已保存，可以离线游玩。',
      shared: '两个章节的场景、人物、敌人和声音，只需下载一次。',
      optional: '可下载全部内容供离线游玩。已有文件会复用，只下载缺少的内容。',
      strip: (a,b) => `正在下载冒险内容 · ${a} / ${b}`,
      progress: (a,b) => `正在保存资源 · ${a} / ${b}`, error: '下载未完成。请检查网络和可用空间后重试，已保存文件会继续复用。',
      unavailable: '当前无法保存离线资源，本次远征将联网加载。',
      online: '联网继续', download: '下载并开始', all: '下载全部离线内容', retry: '重试下载', close: '返回', cancel: '取消下载',
      clear: '移除已下载的额外内容', protected: '正在使用的远征资源无法移除。请关闭其他游戏窗口，并先返回章节菜单。',
      removed: '额外下载已移除，游戏进度和启动资源已保留。',
      core: '启动与公共界面', combat: '两个章节的资源包', optionalGroup: '制作名单与附属文件', saved: '已保存', missing: '未下载', used: n => `已保存内容：${n}`},
  };
  const bytes = n => n < 1048576 ? `${Math.ceil(n / 1024)} KB` : `${(n / 1048576).toFixed(1)} MB`;
  let mode = 'manage', stage = 0, status = null, phase = 'checking', busy = false;
  let received = 0, total = 0, generation = 0, currentWorker;
  // The pack of the chapters: whether it is there, and its download while it runs.
  const pack = {there: false, coming: null, received: 0, total: 0};
  function render() {
    const t = text[language()] || text.en;
    strip.hidden = !pack.coming || !pack.total || dialog.open;
    strip.textContent = t.strip(bytes(pack.received), bytes(pack.total));
    strip.style.setProperty('--share', `${100 * pack.received / Math.max(1, pack.total)}%`);
    if (mode === 'chapter' && pack.coming) ({received, total} = pack);
    title.textContent = t[mode === 'chapter' ? 'chapter' : 'manage'];
    summary.textContent = phase === 'progress' ? t.progress(bytes(received), bytes(total)) :
      ['error','protected','removed','unavailable'].includes(phase) ? t[phase] :
      !status ? t.checking : status.downloadBytes ? t.size(bytes(status.downloadBytes)) : t.ready;
    note.textContent = t[mode === 'chapter' ? 'shared' : 'optional'];
    confirm.textContent = phase === 'unavailable' ? t.online : phase === 'error' ? t.retry : t[mode === 'chapter' ? 'download' : 'all'];
    confirm.hidden = mode === 'manage' && (status?.ready === true || phase === 'unavailable');
    confirm.disabled = busy || phase === 'checking';
    close.textContent = t[busy ? 'cancel' : 'close'];
    remove.textContent = t.clear;
    remove.hidden = mode !== 'manage'; remove.disabled = busy || !status;
    meter.hidden = phase !== 'progress'; meter.max = Math.max(1,total); meter.value = received;
    groups.replaceChildren();
    if (mode === 'manage' && status) {
      for (const group of status.groups || []) {
        const row = document.createElement('p');
        row.textContent = `${t[group.id === 'optional' ? 'optionalGroup' : group.id] || group.id} · ${group.ready ? t.saved : t.missing} · ${bytes(group.totalBytes - group.downloadBytes)} / ${bytes(group.totalBytes)}`;
        groups.append(row);
      }
    }
    settle();
  }
  // The keys stand on what leads on. While it works they stand on the window itself, so that
  // a second Enter does not stop it.
  const choices = () => [confirm, remove, close].filter(button => !button.hidden && !button.disabled);
  function settle() {
    if (!dialog.open || choices().includes(document.activeElement)) return;
    (choices().includes(confirm) ? confirm : busy || phase === 'checking' ? dialog : close).focus();
  }
  dialog.addEventListener('keydown', event => {
    // The Enter that led here is still held down.
    if (event.key === 'Enter' && event.repeat) event.preventDefault();
    const step = {ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1}[event.key];
    if (!step) return;
    event.preventDefault();
    const all = choices(), at = all.indexOf(document.activeElement);
    all[at < 0 ? 0 : (at + step + all.length) % all.length]?.focus();
  });
  async function rpc(type, onProgress, selected) {
    currentWorker = await worker();
    if (!currentWorker) throw new Error('OFFLINE_STORAGE_UNAVAILABLE');
    return request(currentWorker, type, onProgress, type === 'PREPARE' ? 120000 : 15000, 'client', selected);
  }
  let pinQueue = Promise.resolve();
  function pinGroups(selected) {
    pinQueue = pinQueue.catch(() => {}).then(() => rpc('PIN_GROUPS', null, selected));
    return pinQueue;
  }
  function haveChapters(there) { pack.there = there; window.arpgPackReady = there; }
  function fetchPack() {
    if (!pack.coming) {
      pack.received = pack.total = 0;
      pack.coming = rpc('PREPARE', data => { pack.received = data.received; pack.total = data.total; render(); }, ['combat'])
        .then(result => { haveChapters(true); return result; })
        .finally(() => { pack.coming = null; render(); });
    }
    return pack.coming;
  }
  // The first page has told how much it is. If it does not come, setting out asks for it.
  let brought = Promise.resolve(), stopped = Promise.resolve();
  function bringPack() {
    const missing = error => console.warn('The pack of the chapters has not come', error);
    brought = rpc('STATUS', null, ['combat']).then(({ready}) => {
      if (ready) haveChapters(true);
      else void fetchPack().catch(missing);
    }).catch(missing);
  }
  async function finishChapter(id) {
    haveChapters(true);
    await pinGroups(['combat']).catch(error => console.warn('The pack of the chapters is not pinned', error));
    if (id !== generation) return;
    window.arpgChapterDownload = {stage, status: 'ready'};
    dialog.close();
  }
  async function show(nextMode, nextStage = 0) {
    if (busy) return;
    const id = ++generation;
    mode = nextMode; stage = nextStage; status = null; phase = 'checking';
    if (mode === 'chapter') window.arpgChapterDownload = {stage, status: 'downloading'};
    if (mode === 'chapter') {
      await Promise.all([brought, stopped]);
      if (id !== generation) return;
      if (pack.there) { await finishChapter(id); return; }
    }
    if (!dialog.open) { window.arpgDownloadsOpen = true; dialog.showModal(); dialog.focus(); }
    if (mode === 'chapter' && pack.coming) { await follow(id, pack.coming); return; }
    render();
    try {
      const result = await rpc('STATUS', null, mode === 'chapter' ? ['combat'] : ['all']);
      if (id !== generation) return;
      status = result;
      phase = 'ready';
      if (mode === 'chapter' && status.ready) await finishChapter(id);
    } catch (error) {
      if (id !== generation) return;
      console.warn('Resource status unavailable', error); phase = error.message === 'OFFLINE_STORAGE_UNAVAILABLE' ? 'unavailable' : 'error';
    }
    render();
  }
  confirm.addEventListener('click', () => {
    if (busy) return;
    if (phase === 'unavailable' && mode === 'chapter') {
      haveChapters(true);
      window.arpgChapterDownload = {stage, status: 'ready'}; dialog.close(); return;
    }
    const id = generation; received = 0; total = status?.downloadBytes || 0;
    // One download at a time: what already comes is waited for.
    const everything = async () => {
      await pack.coming?.catch(() => {});
      const result = await rpc('PREPARE', data => {
        if (id !== generation) return;
        received = data.received; total = data.total; render();
      }, ['all']);
      haveChapters(true);
      return result;
    };
    void follow(id, mode === 'chapter' ? fetchPack() : everything());
  });
  // The window shows a download until it is over.
  async function follow(id, download) {
    busy = true; phase = 'progress'; render();
    try {
      const result = await download;
      if (id !== generation) return;
      status = result;
      phase = 'ready';
      if (mode === 'chapter') await finishChapter(id);
    } catch (error) {
      if (id !== generation) return;
      console.warn('Resources remain incomplete', error); phase = 'error';
    } finally {
      if (id === generation) busy = false;
      render();
    }
  }
  function back() {
    const running = busy;
    busy = false; generation++;
    if (mode === 'chapter') {
      window.arpgChapterDownload = {stage, status: 'cancelled'};
      void pinGroups([]).catch(() => {});
    }
    dialog.close();
    if (running) stopped = request(currentWorker, 'CANCEL').then(() => pack.coming).catch(() => {});
  }
  close.addEventListener('click', back);
  dialog.addEventListener('cancel', event => { event.preventDefault(); back(); });
  remove.addEventListener('click', async () => {
    busy = true; render();
    try {
      await rpc('REMOVE_GROUPS', null, ['combat','optional']);
      haveChapters(false);
      status = await rpc('STATUS', null, ['all']); phase = 'removed';
    } catch { phase = 'protected'; }
    finally { busy = false; render(); }
  });
  window.arpgPrepareChapter = stage => { void show('chapter', stage); };
  window.arpgOpenDownloads = () => { void show('manage'); };
  window.arpgReleaseChapter = () => pinGroups([]).catch(() => {});
  return {render, bringPack};
}
