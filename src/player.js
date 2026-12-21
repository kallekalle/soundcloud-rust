(() => {
  'use strict';
  if (self !== top || location.protocol !== 'https:' ||
      !['soundcloud.com','www.soundcloud.com'].includes(location.hostname)) return;
  const $ = sel => document.querySelector(sel);
  const title = () => $('.playbackSoundBadge__titleLink');
  const artist = () => $('.playbackSoundBadge__lightLink');
  const label = el => (el?.title || el?.textContent || '').trim().replace(/\s+/g,' ').slice(0,100);
  const play = () => $('.playControls__play, .playControl');
  const playing = () => !!play()?.classList.contains('playing');
  const controls = {
    play: () => play()?.click(),
    next: () => $('.skipControl__next')?.click(),
    prev: () => $('.skipControl__previous')?.click(),
    genius: () => {
      const q = [label(artist()),label(title())].filter(Boolean).join(' ');
      if(q) window.open('https://genius.com/search?q='+encodeURIComponent(q),'_blank');
    }
  };
  // Only allocate a Web Audio graph on explicit request. Leave ordinary playback alone.
  let context, gain, boost = 1;
  const wired = new WeakSet();
  function connect(media) {
    if (!gain || wired.has(media)) return;
    try {
      const u = new URL(media.currentSrc || media.src, location.href);
      if (u.origin !== location.origin && !media.crossOrigin) return;
      context.createMediaElementSource(media).connect(gain);
      wired.add(media);
    } catch {}
  }
  function volume(n) {
    if (![1,1.25,1.5,1.75,2,2.25,2.5,2.75,3].includes(n)) return;
    if (!context && n === 1) return;
    if (!context) {
      context = new AudioContext();
      gain = context.createGain();
      gain.connect(context.destination);
    }
    boost = n;
    gain.gain.value = boost;
    context.resume().catch(()=>{});
    document.querySelectorAll('audio,video').forEach(connect);
    if(lastMedia) connect(lastMedia);
  }
  let lastMedia;
  const start = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function(...args) {
    lastMedia = this;
    connect(this);
    return start.apply(this,args);
  };
  const send = msg => {
    if(window.webkit?.messageHandlers?.track) window.webkit.messageHandlers.track.postMessage(msg);
    else window.chrome?.webview?.postMessage(msg);
  };
  let last = '', mini, line, by, toggle, cover;
  function refresh() {
    const t = label(title()), a = label(artist()), on = playing();
    const text = on && t ? t+'\n'+a : '';
    if (text !== last) { last = text; send(text); }
    if (!mini) return;
    if(line.textContent !== (t || 'SoundCloud')) line.textContent = t || 'SoundCloud';
    if(by.textContent !== (a || 'Choose a track')) by.textContent = a || 'Choose a track';
    toggle.textContent = on ? 'Ⅱ' : '▶';
    toggle.title = on ? 'Pause' : 'Play';
    const art = $('.playbackSoundBadge__avatar .sc-artwork, .playbackSoundBadge .sc-artwork');
    cover.style.backgroundImage = art ? getComputedStyle(art).backgroundImage : 'none';
  }
  function install() {
    const css = document.createElement('style');
    css.id = 'sc-lite-filters';
    css.textContent = `
      /* Hide the tracks without disabling wheel, trackpad or keyboard scrolling. */
      html, body, body * {
        scrollbar-width: none !important;
      }
      ::-webkit-scrollbar {
        display: none !important;
        width: 0 !important;
        height: 0 !important;
      }
      @media (max-height:200px) {
        html, body { overflow: hidden !important; }
      }
      .header__upsellWrapper, .header__upsellWrapper.left,
      .l-product-banners, .l-product-banners.l-inner-fullwidth,
      .trackMonetizationSidebarUpsell, .quotaMeterWrapper,
      article.sidebarModule.mobileApps, div.sidebarModule,
      a.creatorSubscriptionsButton.profileMenu__premium,
      a.headerMenu__link.profileMenu__premium[href^="https://checkout.soundcloud.com/artist"],
      .adContainer, .audioAd, .playControls__ad, .adBanner, .promotedSound,
      [data-testid="ad-slot"], iframe[src*="doubleclick.net"] {
        display: none !important;
        visibility: hidden !important;
        pointer-events: none !important;
        opacity: 0 !important;
        height: 0 !important;
        margin: 0 !important;
        padding: 0 !important;
      }
      /* Isolate :has so older WebViews still apply the main filters. */
      li:has(> a.creatorSubscriptionsButton.profileMenu__premium),
      li:has(> a.headerMenu__link.profileMenu__premium[href^="https://checkout.soundcloud.com/artist"]),
      .soundList__item:has(.sc-promoted-icon-medium) {
        display: none !important;
      }
    `;
    document.head.append(css);
    const el = document.createElement('div');
    el.id = 'sc-lite-player';
    const shadow = el.attachShadow({mode:'closed'});
    shadow.innerHTML = '<style>:host{display:none!important}@media(max-height:200px){:host{display:flex!important;position:fixed;inset:0;background:#141414;color:white;align-items:center;gap:12px;padding:0 16px;z-index:2147483647;font:14px system-ui}}i{width:50px;height:50px;background:#ff5500 center/cover;border-radius:6px}section{flex:1;min-width:0}b,small{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}small{color:#aaa;margin-top:4px}button{border:0;background:none;color:white;cursor:pointer;font-size:16px;padding:4px}button:hover{color:#f60}#play{background:#ff5500;color:#101010;border-radius:50%;width:40px;height:40px;font-weight:bold}</style><i></i><section><b></b><small></small></section><button id="prev" title="Previous">❙◀</button><button id="play"></button><button id="next" title="Next">▶❙</button>';
    for (const b of shadow.querySelectorAll('button')) b.onclick = controls[b.id];
    line = shadow.querySelector('b'); by = shadow.querySelector('small');
    toggle = shadow.querySelector('#play'); cover = shadow.querySelector('i');
    document.body.append(el); mini = el;
    const watch = new MutationObserver(bind);
    let bar;
    // Ignore elapsed time and buffered progress updates during playback.
    const changes = new MutationObserver(records => {
      if (records.some(r => r.target.closest?.('.playbackSoundBadge,.playControls__play,.playControl') ||
          (r.type === 'childList' && r.target === bar))) refresh();
    });
    function bind() {
      const current = $('.playControls');
      if(current === bar) return;
      changes.disconnect(); bar = current;
      if(bar) {
        changes.observe(bar,{childList:true,subtree:true,attributes:true,attributeFilter:['class','title']});
        watch.disconnect();
        watch.observe(bar.parentNode,{childList:true});
      } else {
        watch.observe(document.body,{childList:true,subtree:true});
      }
      refresh();
    }
    bind();
    refresh();
    const ms = navigator.mediaSession;
    if(ms) for(const [key,fn] of Object.entries({
      play:()=>{if(!playing())controls.play()},pause:()=>{if(playing())controls.play()},
      nexttrack:controls.next,previoustrack:controls.prev
    })) try{ms.setActionHandler(key,fn)}catch{}
  }
  addEventListener('pagehide', () => { if (last) send(''); });
  window.scLite = { ...controls, volume };
  addEventListener('keydown', e=>{
    if((e.metaKey || e.ctrlKey) && e.shiftKey && e.code === 'KeyL'){
      e.preventDefault(); controls.genius();
    }
  });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded',install,{once:true});
  else install();
})();
