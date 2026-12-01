(() => {
  const config = window.__twitchMultiStreamAudio;
  if (!config || typeof config.channel !== "string") return;

  const channel = config.channel;
  let muted = Boolean(config.muted);
  const observed = new WeakSet();
  const volumeMemory = new WeakMap();

  const notify = (type, audible) => {
    if (!window.ipc) return;
    window.ipc.postMessage(JSON.stringify({ type, channel, audible }));
  };

  const apply = (video) => {
    if (!(video instanceof HTMLVideoElement)) return;
    if (!observed.has(video)) {
      observed.add(video);
      volumeMemory.set(video, video.volume > 0 ? video.volume : 1);
      video.addEventListener("volumechange", () => {
        if (video.volume > 0) volumeMemory.set(video, video.volume);
        if (!video.muted && video.volume > 0) {
          notify("set_multi_stream_audio", true);
        }
      });
    }
    if (!muted && video.volume === 0) {
      video.volume = volumeMemory.get(video) || 1;
    }
    if (video.muted !== muted) video.muted = muted;
  };

  const scan = (node) => {
    if (node instanceof HTMLVideoElement) {
      apply(node);
    } else if (node && typeof node.querySelectorAll === "function") {
      node.querySelectorAll("video").forEach(apply);
    }
  };

  window.__twitchMultiStreamSetMuted = (nextMuted) => {
    muted = Boolean(nextMuted);
    document.querySelectorAll("video").forEach(apply);
  };

  new MutationObserver((records) => {
    records.forEach((record) => record.addedNodes.forEach(scan));
  }).observe(document, { childList: true, subtree: true });

  document.querySelectorAll("video").forEach(apply);
  notify("multi_stream_audio_ready");

  try {
    const adEvents = new BroadcastChannel("my-adblock-twitch");
    adEvents.addEventListener("message", (event) => {
      if (event.data === "ad-end" && !muted) {
        window.__twitchMultiStreamSetMuted(false);
      }
    });
  } catch (error) {
    console.warn("[Twitch client] Could not listen for ad-end audio recovery:", error);
  }
})();
