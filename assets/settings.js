(() => {
  const config = window.__twitchClientConfig;
  if (!config || window.top !== window) return;

  let settingsHost = null;
  let settingsPanelOpen = false;
  for (const eventType of ["keydown", "keypress", "keyup"]) {
    window.addEventListener(
      eventType,
      (event) => {
        if (
          settingsPanelOpen &&
          settingsHost &&
          event.composedPath().includes(settingsHost)
        ) {
          event.stopImmediatePropagation();
        }
      },
      true,
    );
  }

  const mount = () => {
    if (!document.documentElement) return false;
    if (document.getElementById("twitch-client-settings")) return true;

    const navContainer = document.querySelector(
      '[data-a-target="top-nav-container"]',
    );
    if (!navContainer) return false;

    const host = document.createElement("div");
    host.id = "twitch-client-settings";
    host.style.cssText =
      "all:initial;display:flex;align-items:center;flex:0 0 auto;margin-inline-start:8px;position:relative;z-index:2147483647";
    navContainer.appendChild(host);
    settingsHost = host;

    const root = host.attachShadow({ mode: "closed" });
    const style = document.createElement("style");
    style.textContent = `
      :host {
        all: initial;
        font: 14px/1.45 "Segoe UI", sans-serif;
        color: var(--color-text-base, #e6eefb);
        --client-background: var(--color-background-base, #0b1424);
        --client-surface: var(--color-background-alt, #101c30);
        --client-raised: var(--color-background-alt-2, #15243b);
        --client-border: var(--color-border-base, #2a4262);
        --client-text: var(--color-text-base, #e6eefb);
        --client-muted: var(--color-text-alt, #b9c9dd);
        --client-accent: var(--color-accent, #4fc3ff);
        --client-primary: var(--color-background-button-primary-default, #2563eb);
        --client-primary-hover: var(--color-background-button-primary-hover, #1d4ed8);
      }
    * { box-sizing: border-box; }
    button, select { font: inherit; }
    #open, #close, .save {
      color: var(--client-text); background: var(--client-primary); border: 0; border-radius: 8px;
      padding: 9px 13px; font-weight: 600; cursor: pointer;
    }
    #open:hover, .save:hover { background: var(--client-primary-hover); }
    #open { box-shadow: 0 2px 12px #0008; }
    .action { width:100%; margin-top:8px; text-align:left; }
    #streams {
      width:100%; margin-top:8px; padding:8px; color:var(--client-text);
      background:var(--client-surface); border:1px solid var(--color-border-input, var(--client-border)); border-radius:6px;
    }
    #panel {
      width: 340px; max-height: min(75vh, 620px); overflow: auto;
      margin-top: 8px; padding: 18px; border-radius: 12px;
      color: var(--client-text); background: var(--client-background); border: 1px solid var(--client-border);
      box-shadow: 0 8px 32px #000a;
    }
    #panel[hidden] { display: none; }
    header { display:flex; align-items:center; justify-content:space-between; margin-bottom:14px; }
    h2 { margin:0; font-size:17px; }
    #close { padding:3px 9px; background:var(--client-surface); }
    h3 { margin:18px 0 8px; font-size:13px; color:var(--client-accent); }
    label { display:flex; align-items:center; gap:9px; padding:7px 0; cursor:pointer; }
    input { accent-color:var(--client-accent); }
    select { width:100%; padding:8px; color:var(--client-text); background:var(--client-surface); border:1px solid var(--color-border-input, var(--client-border)); border-radius:6px; }
    p { margin:8px 0; color:var(--client-muted); font-size:12px; }
    .notice { margin-top:14px; padding:9px; border-radius:7px; background:var(--client-raised); }
    .empty { color:var(--client-muted); font-style:italic; }
    `;
    root.appendChild(style);

    const openButton = document.createElement("button");
    openButton.id = "open";
    openButton.type = "button";
    openButton.textContent = "Client settings";
    root.appendChild(openButton);

    const panel = document.createElement("section");
    panel.id = "panel";
    panel.hidden = true;
    panel.setAttribute("role", "dialog");
    panel.setAttribute("aria-label", "Client settings");
    root.appendChild(panel);

    const panelHeader = document.createElement("header");
    const title = document.createElement("h2");
    title.textContent = "Client settings";
    const closeButton = document.createElement("button");
    closeButton.id = "close";
    closeButton.type = "button";
    closeButton.textContent = "Close";
    panelHeader.append(title, closeButton);
    panel.appendChild(panelHeader);

    const addSection = (text) => {
      const heading = document.createElement("h3");
      heading.textContent = text;
      panel.appendChild(heading);
    };
    const send = (message) => {
      if (!window.ipc) {
        window.alert("The client settings bridge is unavailable. Restart the app and try again.");
        return;
      }
      window.ipc.postMessage(JSON.stringify(message));
    };
    const addAction = (text, onClick) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "save action";
      button.textContent = text;
      button.addEventListener("click", onClick);
      panel.appendChild(button);
      return button;
    };

    addSection("Themes");
    const themeSelect = document.createElement("select");
    themeSelect.setAttribute("aria-label", "Theme");
    const defaultTheme = document.createElement("option");
    defaultTheme.value = "";
    defaultTheme.textContent = "Twitch default";
    themeSelect.appendChild(defaultTheme);
    for (const theme of config.themes) {
      const option = document.createElement("option");
      option.value = theme;
      option.textContent = theme.replace(/\.css$/i, "").replace(/[-_]/g, " ");
      themeSelect.appendChild(option);
    }
    themeSelect.value = config.settings.theme || "";
    themeSelect.addEventListener("change", () => {
      send({ type: "set_theme", name: themeSelect.value || null });
    });
    panel.appendChild(themeSelect);
    const themeHint = document.createElement("p");
    themeHint.textContent = "Add .css files to the themes folder. Theme changes reload Twitch.";
    panel.appendChild(themeHint);

    addSection("Playback");
    addAction("Picture-in-Picture", () => {
      if (document.pictureInPictureElement) {
        document.exitPictureInPicture().catch((error) => {
          window.alert(`Could not close Picture-in-Picture: ${error.message}`);
        });
        return;
      }
      if (
        !document.pictureInPictureEnabled ||
        typeof HTMLVideoElement.prototype.requestPictureInPicture !== "function"
      ) {
        window.alert("Picture-in-Picture is not available in this Twitch player.");
        return;
      }
      const video = [...document.querySelectorAll("video")]
        .filter(
          (element) =>
            !element.paused &&
            !element.ended &&
            element.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA,
        )
        .map((element) => {
          const bounds = element.getBoundingClientRect();
          return { element, area: bounds.width * bounds.height };
        })
        .filter(({ area }) => area > 0)
        .sort((left, right) => right.area - left.area)[0]?.element;
      if (!video) {
        window.alert("Start a Twitch stream before opening Picture-in-Picture.");
        return;
      }
      video.disablePictureInPicture = false;
      video.requestPictureInPicture().catch((error) => {
        window.alert(`Could not open Picture-in-Picture: ${error.message}`);
      });
    });
    const streamsInput = document.createElement("input");
    streamsInput.id = "streams";
    streamsInput.type = "text";
    streamsInput.placeholder = "otherchannel, anotherchannel, ...";
    streamsInput.setAttribute("aria-label", "Additional Twitch channels for multi-stream");
    panel.appendChild(streamsInput);
    const streamsHint = document.createElement("p");
    const nonChannelRoutes = new Set([
      "about",
      "clips",
      "creatorcamp",
      "directory",
      "downloads",
      "drops",
      "inventory",
      "jobs",
      "login",
      "logout",
      "moderator",
      "p",
      "search",
      "settings",
      "signup",
      "store",
      "subscriptions",
      "turbo",
      "user",
      "videos",
      "wallet",
    ]);
    const getCurrentChannel = () => {
      const channel = location.pathname.split("/").filter(Boolean)[0] || "";
      return /^[a-zA-Z0-9_]{1,25}$/.test(channel) &&
        !nonChannelRoutes.has(channel.toLowerCase())
        ? channel
        : "";
    };
    const updateStreamsHint = () => {
      const channel = getCurrentChannel();
      streamsHint.textContent = channel
        ? `The open channel (${channel}) is included. Enter 1-3 other channel names, separated by commas.`
        : "Open a Twitch channel page to include its stream, then enter 1-3 other channel names.";
    };
    updateStreamsHint();
    panel.appendChild(streamsHint);
    addAction("Open multi-stream", () => {
      const currentChannel = getCurrentChannel();
      if (!currentChannel) {
        window.alert("Open a Twitch channel page first so its stream can be included.");
        return;
      }
      const additionalChannels = streamsInput.value
        .split(",")
        .map((channel) => channel.trim())
        .filter(Boolean);
      const channels = [currentChannel, ...additionalChannels];
      const validName = /^[a-zA-Z0-9_]{1,25}$/;
      if (
        additionalChannels.length < 1 ||
        additionalChannels.length > 3 ||
        channels.some((channel) => !validName.test(channel)) ||
        new Set(channels.map((channel) => channel.toLowerCase())).size !==
          channels.length
      ) {
        window.alert("Enter 1-3 unique additional channel names (letters, numbers, and underscores).");
        return;
      }
      send({ type: "open_multi_stream", channels });
    });
    addAction("Inspect page (F12)", () => {
      send({ type: "open_dev_tools" });
    });

    addSection("Resource limiter");
    const cpuSelect = document.createElement("select");
    cpuSelect.setAttribute("aria-label", "CPU limit");
    for (const [value, text] of [
      ["", "Unlimited CPU"],
      ["25", "25% CPU"],
      ["50", "50% CPU"],
      ["75", "75% CPU"],
      ["100", "100% CPU"],
    ]) {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = text;
      cpuSelect.appendChild(option);
    }
    cpuSelect.value = config.settings.resource_cpu_percent?.toString() || "";
    panel.appendChild(cpuSelect);

    const ramSelect = document.createElement("select");
    ramSelect.setAttribute("aria-label", "RAM limit");
    for (const [value, text] of [
      ["", "Unlimited RAM"],
      ["512", "512 MB RAM"],
      ["1024", "1 GB RAM"],
      ["2048", "2 GB RAM"],
      ["4096", "4 GB RAM"],
      ["8192", "8 GB RAM"],
      ["16384", "16 GB RAM"],
    ]) {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = text;
      ramSelect.appendChild(option);
    }
    ramSelect.value = config.settings.resource_ram_mb?.toString() || "";
    ramSelect.style.marginTop = "8px";
    panel.appendChild(ramSelect);

    addAction("Apply resource limits", () => {
      send({
        type: "set_resource_limits",
        cpu_percent: cpuSelect.value ? Number(cpuSelect.value) : null,
        ram_mb: ramSelect.value ? Number(ramSelect.value) : null,
      });
    });
    const resourceHint = document.createElement("p");
    resourceHint.textContent =
      "Applies Windows process limits to the Twitch client. WebView2 child processes may remain outside the same job.";
    panel.appendChild(resourceHint);

    addSection("Plugins");
    if (config.plugins.length === 0) {
      const empty = document.createElement("p");
      empty.className = "empty";
      empty.textContent = "No plugins found. Add .js files to the plugins folder.";
      panel.appendChild(empty);
    }
    for (const plugin of config.plugins) {
      const label = document.createElement("label");
      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.checked = config.settings.plugins.includes(plugin);
      checkbox.addEventListener("change", () => {
        send({
          type: "set_plugin",
          name: plugin,
          enabled: checkbox.checked,
        });
      });
      const name = document.createElement("span");
      name.textContent = plugin
        .replace(/\.(?:js|yaml)$/i, "")
        .replace(/[-_]/g, " ");
      label.append(checkbox, name);
      panel.appendChild(label);
    }
    const warning = document.createElement("p");
    warning.className = "notice";
    warning.textContent =
      "Plugins run with access to Twitch pages and your signed-in session. Only enable scripts you trust.";
    panel.appendChild(warning);

    openButton.addEventListener("click", () => {
      panel.hidden = !panel.hidden;
      settingsPanelOpen = !panel.hidden;
      if (settingsPanelOpen) updateStreamsHint();
    });
    closeButton.addEventListener("click", () => {
      panel.hidden = true;
      settingsPanelOpen = false;
    });
    return true;
  };

  if (!mount()) {
    const observer = new MutationObserver(() => {
      if (mount()) observer.disconnect();
    });
    observer.observe(document, { childList: true, subtree: true });
  }
})();
