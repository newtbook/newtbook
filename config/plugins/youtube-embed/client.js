(function () {
  function parseTimestamp(raw) {
    if (!raw) return 0;
    if (/^\d+s?$/i.test(raw)) {
      return parseInt(raw, 10) || 0;
    }
    let total = 0;
    const hours = raw.match(/(\d+)h/i);
    const mins = raw.match(/(\d+)m/i);
    const secs = raw.match(/(\d+)s/i);
    if (hours) total += parseInt(hours[1], 10) * 3600;
    if (mins) total += parseInt(mins[1], 10) * 60;
    if (secs) total += parseInt(secs[1], 10);
    return total;
  }

  function extractVideoId(raw) {
    const str = (raw || '').trim();
    if (/^[a-zA-Z0-9_-]{11}$/.test(str)) {
      return str;
    }
    const match = str.match(
      /(?:youtu\.be\/|youtube(?:-nocookie)?\.com\/(?:embed\/|v\/|watch\?v=|watch\?.+&v=|shorts\/))([\w-]{11})/
    );
    return match ? match[1] : null;
  }

  function extractTimestamp(raw) {
    const str = (raw || '').trim();
    const startMatch = str.match(/[?&#]start=(\d+)/i);
    if (startMatch) {
      return parseInt(startMatch[1], 10) || 0;
    }
    const tMatch = str.match(/[?&#]t=([0-9hms]+)/i);
    if (tMatch) {
      return parseTimestamp(tMatch[1]);
    }
    return 0;
  }

  function getSettings() {
    const getSetting =
      typeof window.newtbook?.getSetting === 'function'
        ? window.newtbook.getSetting
        : () => undefined;

    const defaultWidth = Number(getSetting('default_width', 'youtube-embed')) || 640;
    const privacyEnhancedVal = getSetting('privacy_enhanced', 'youtube-embed');
    const privacyEnhanced = privacyEnhancedVal !== undefined ? Boolean(privacyEnhancedVal) : true;
    const relSameChannelVal = getSetting('rel_same_channel', 'youtube-embed');
    const relSameChannel = relSameChannelVal !== undefined ? Boolean(relSameChannelVal) : true;
    const playsinlineVal = getSetting('playsinline', 'youtube-embed');
    const playsinline = playsinlineVal !== undefined ? Boolean(playsinlineVal) : true;
    const showControlsVal = getSetting('show_controls', 'youtube-embed');
    const showControls = showControlsVal !== undefined ? Boolean(showControlsVal) : true;
    const autoplayVal = getSetting('autoplay', 'youtube-embed');
    const autoplay = autoplayVal !== undefined ? Boolean(autoplayVal) : false;

    return {
      defaultWidth,
      privacyEnhanced,
      relSameChannel,
      playsinline,
      showControls,
      autoplay,
    };
  }

  function buildEmbedUrl(videoId, startSeconds, settings) {
    const host = settings.privacyEnhanced ? 'www.youtube-nocookie.com' : 'www.youtube.com';
    const params = new URLSearchParams();
    if (settings.relSameChannel) {
      params.set('rel', '0');
    }
    if (settings.playsinline) {
      params.set('playsinline', '1');
    }
    if (!settings.showControls) {
      params.set('controls', '0');
    } else {
      params.set('controls', '1');
    }
    if (settings.autoplay) {
      params.set('autoplay', '1');
      params.set('mute', '1');
    }
    if (startSeconds > 0) {
      params.set('start', String(startSeconds));
    }
    const query = params.toString();
    return `https://${host}/embed/${videoId}${query ? '?' + query : ''}`;
  }

  function refreshAllPlayers() {
    const settings = getSettings();
    document.querySelectorAll('.youtube-embed-card').forEach((card) => {
      card.style.maxWidth = `${settings.defaultWidth}px`;
      const iframe = card.querySelector('iframe');
      const videoId = card.getAttribute('data-video-id');
      const start = parseInt(card.getAttribute('data-start') || '0', 10);
      if (iframe && videoId) {
        iframe.src = buildEmbedUrl(videoId, start, settings);
      }
    });
  }

  if (window.newtbook && window.newtbook.registerCodeblockRenderer) {
    if (typeof window.newtbook.onSettingChange === 'function') {
      const keys = [
        'default_width',
        'privacy_enhanced',
        'rel_same_channel',
        'playsinline',
        'show_controls',
        'autoplay',
      ];
      keys.forEach((key) => {
        window.newtbook.onSettingChange(key, (val, namespace) => {
          if (!namespace || namespace === 'youtube-embed') {
            refreshAllPlayers();
          }
        });
      });
    }

    window.newtbook.registerCodeblockRenderer('youtube', (container, code) => {
      const videoId = extractVideoId(code);
      if (!videoId) {
        container.innerHTML = `
          <div class="text-xs text-red-400 font-mono p-2 bg-red-900/20 border border-red-800 rounded">
            Invalid YouTube URL or Video ID: ${code}
          </div>
        `;
        return;
      }

      const startSeconds = extractTimestamp(code);
      const settings = getSettings();
      const embedUrl = buildEmbedUrl(videoId, startSeconds, settings);

      container.innerHTML = `
        <div class="youtube-embed-card my-4 p-4 rounded bg-[#161413] border border-[#383431] flex flex-col gap-2" style="max-width: ${settings.defaultWidth}px;" data-video-id="${videoId}" data-start="${startSeconds}">
          <div class="flex items-center justify-between text-xs font-semibold text-emerald-400">
            <div class="flex items-center gap-2">
              <span>▶ YouTube Video Embed</span>
              <span class="text-stone-500 text-[10px]">(${videoId}${startSeconds > 0 ? ` @ ${startSeconds}s` : ''})</span>
            </div>
          </div>
          <div class="w-full aspect-video rounded overflow-hidden bg-black border border-stone-800">
            <iframe
              class="w-full h-full border-0"
              src="${embedUrl}"
              title="YouTube video player"
              loading="lazy"
              allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
              allowfullscreen
            ></iframe>
          </div>
        </div>
      `;
    });
  }
})();
