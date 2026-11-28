(() => {
  const HOST_ID = "twitch-client-multistream-add";
  const config = window.__twitchMultiStream || {};
  let channels = Array.isArray(config.channels) ? config.channels.slice() : [];
  const maxChannels = Number.isFinite(config.max) ? config.max : 4;

  if (window.__twitchMultiStream && window.__twitchMultiStream.__installed) {
    window.__twitchMultiStream.setChannels(channels);
    return;
  }

  const host = document.createElement("div");
  host.id = HOST_ID;
  host.style.cssText =
    "all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none;";
  const root = host.attachShadow({ mode: "closed" });
  const style = document.createElement("style");
  style.textContent = `
    * { box-sizing: border-box; }
    .add-button {
      position: fixed;
      top: 10px;
      left: 50%;
      display: inline-flex;
      align-items: center;
      gap: 7px;
      padding: 8px 13px;
      border: 1px solid #585b70;
      border-radius: 999px;
      color: #fff;
      background: #181825e6;
      box-shadow: 0 6px 24px #000a;
      font: 600 13px/1 "Segoe UI", sans-serif;
      cursor: pointer;
      opacity: 0;
      pointer-events: none;
      transform: translateX(-50%) translateY(-6px);
      transition: opacity .16s ease, transform .16s ease;
      z-index: 2;
    }
    .add-button.visible {
      opacity: 1;
      pointer-events: auto;
      transform: translateX(-50%) translateY(0);
    }
    .add-button:hover {
      background: #9147ff;
      border-color: #b98cff;
    }
    .add-button .plus {
      font-size: 16px;
      line-height: 1;
    }
    .backdrop {
      position: fixed;
      inset: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: 24px;
      background: #000a;
      pointer-events: auto;
      z-index: 1;
    }
    .backdrop[hidden] {
      display: none;
    }
    .dialog {
      display: flex;
      flex-direction: column;
      width: min(440px, 100%);
      max-height: min(72vh, 620px);
      overflow: hidden;
      color: #e6e9ef;
      background: #181825;
      border: 1px solid #45475a;
      border-radius: 12px;
      box-shadow: 0 18px 60px #000c;
      font: 14px/1.45 "Segoe UI", sans-serif;
    }
    header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 16px 18px 0;
    }
    h2 {
      margin: 0;
      font-size: 17px;
    }
    .close {
      padding: 6px 10px;
      border: 0;
      border-radius: 7px;
      color: #e6e9ef;
      background: #313244;
      font: inherit;
      font-weight: 600;
      cursor: pointer;
    }
    .close:hover {
      background: #45475a;
    }
    .search {
      margin: 14px 18px 8px;
      padding: 9px 11px;
      color: #e6e9ef;
      background: #313244;
      border: 1px solid #585b70;
      border-radius: 8px;
      font: inherit;
      outline: none;
    }
    .search:focus {
      border-color: #cba6f7;
    }
    .status {
      min-height: 18px;
      margin: 0 18px 8px;
      color: #bac2de;
      font-size: 12px;
    }
    .status.error {
      color: #f38ba8;
    }
    .list {
      min-height: 120px;
      overflow: auto;
      padding: 0 10px 12px;
    }
    .row {
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 9px 8px;
      border-radius: 8px;
    }
    .row:hover {
      background: #313244;
    }
    .avatar {
      display: grid;
      flex: 0 0 auto;
      place-items: center;
      width: 32px;
      height: 32px;
      border-radius: 50%;
      color: #cdd6f4;
      background: #45475a;
      font-weight: 700;
      text-transform: uppercase;
    }
    .info {
      flex: 1;
      min-width: 0;
    }
    .name {
      overflow: hidden;
      font-weight: 600;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .meta {
      overflow: hidden;
      color: #a6adc8;
      font-size: 12px;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .add {
      flex: 0 0 auto;
      padding: 7px 11px;
      border: 0;
      border-radius: 7px;
      color: #fff;
      background: #9147ff;
      font: inherit;
      font-weight: 600;
      cursor: pointer;
    }
    .add:hover {
      background: #a970ff;
    }
    .add:disabled {
      opacity: .5;
      cursor: default;
    }
    .empty {
      padding: 18px 8px;
      color: #a6adc8;
      font-style: italic;
      text-align: center;
    }
  `;
  root.appendChild(style);

  const button = document.createElement("button");
  button.type = "button";
  button.className = "add-button";
  button.setAttribute("aria-label", "Add a live channel to the multi-stream");
  button.innerHTML = '<span class="plus">+</span><span>Add channel</span>';
  root.appendChild(button);

  const backdrop = document.createElement("div");
  backdrop.className = "backdrop";
  backdrop.hidden = true;
  root.appendChild(backdrop);

  const dialog = document.createElement("section");
  dialog.className = "dialog";
  dialog.setAttribute("role", "dialog");
  dialog.setAttribute("aria-modal", "true");
  dialog.setAttribute("aria-label", "Add a live channel to the multi-stream");

  const header = document.createElement("header");
  const heading = document.createElement("h2");
  heading.textContent = "Add live channel";
  const close = document.createElement("button");
  close.type = "button";
  close.className = "close";
  close.textContent = "Close";
  header.append(heading, close);

  const search = document.createElement("input");
  search.type = "search";
  search.className = "search";
  search.placeholder = "Search live channels…";
  search.setAttribute("aria-label", "Search live channels");

  const status = document.createElement("p");
  status.className = "status";

  const list = document.createElement("div");
  list.className = "list";
  list.setAttribute("role", "list");

  dialog.append(header, search, status, list);
  backdrop.appendChild(dialog);

  const GQL_URL = "https://gql.twitch.tv/gql";
  const CLIENT_ID = "kimne78kx3ncx6brgo4mv6wki5h1ko";
  const DIRECTORY_QUERY = `
    query MultiStreamDirectory($first: Int!) {
      streams(first: $first) {
        edges {
          node {
            id
            viewersCount
            broadcaster { login displayName }
            game { name }
          }
        }
      }
    }
  `;
  const CHANNEL_QUERY = `
    query MultiStreamChannel($login: String!) {
      user(login: $login) {
        login
        displayName
        stream { id viewersCount game { name } }
      }
    }
  `;

  let panelOpen = false;
  let hideTimer = 0;
  let lookupTimer = 0;
  let allChannels = [];
  let directoryLoaded = false;
  let directoryLoading = false;
  let directoryError = "";
  let query = "";
  const lookupCache = new Map();
  const extraChannels = new Map();

  const gql = async (queryText, variables) => {
    const response = await fetch(GQL_URL, {
      method: "POST",
      headers: {
        "Client-ID": CLIENT_ID,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ query: queryText, variables }),
      credentials: "omit",
    });
    if (!response.ok) {
      throw new Error(`Twitch returned ${response.status}`);
    }
    const payload = await response.json();
    if (Array.isArray(payload.errors) && payload.errors.length > 0) {
      throw new Error(payload.errors[0].message || "Twitch request failed");
    }
    return payload.data || {};
  };

  const toChannel = (node) => ({
    login: node.broadcaster.login,
    displayName: node.broadcaster.displayName || node.broadcaster.login,
    game: node.game?.name || "",
    viewers: node.viewersCount || 0,
  });

  const formatViewers = (value) => {
    if (!Number.isFinite(value) || value <= 0) return "0 viewers";
    if (value >= 1000000) return `${(value / 1000000).toFixed(1)}M viewers`;
    if (value >= 1000) return `${(value / 1000).toFixed(1)}K viewers`;
    return `${Math.round(value)} viewers`;
  };

  const currentChannelSet = () =>
    new Set(channels.map((channel) => channel.toLowerCase()));

  const showButton = () => {
    if (panelOpen) return;
    button.classList.add("visible");
    clearTimeout(hideTimer);
    hideTimer = window.setTimeout(() => {
      if (!panelOpen) button.classList.remove("visible");
    }, 2400);
  };

  const hideButton = () => {
    clearTimeout(hideTimer);
    button.classList.remove("visible");
  };

  const render = () => {
    const current = currentChannelSet();
    const needle = query.trim().toLowerCase();
    const source = [...allChannels, ...extraChannels.values()];
    const seen = new Set();
    const matches = [];

    for (const channel of source) {
      const key = channel.login.toLowerCase();
      if (seen.has(key)) continue;
      seen.add(key);
      if (current.has(key)) continue;
      if (
        needle &&
        !channel.login.toLowerCase().includes(needle) &&
        !channel.displayName.toLowerCase().includes(needle) &&
        !channel.game.toLowerCase().includes(needle)
      ) {
        continue;
      }
      matches.push(channel);
    }
    matches.sort((left, right) => right.viewers - left.viewers);

    if (directoryLoading && !directoryLoaded) {
      status.textContent = "Loading live channels…";
      status.classList.remove("error");
    } else if (directoryError) {
      status.textContent = `Could not load live channels: ${directoryError}`;
      status.classList.add("error");
    } else if (channels.length >= maxChannels) {
      status.textContent = `Multi-stream is full (${maxChannels} channels).`;
      status.classList.remove("error");
    } else {
      status.textContent = "";
      status.classList.remove("error");
    }

    list.replaceChildren();
    if (matches.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty";
      empty.textContent = directoryLoading
        ? "Loading…"
        : needle
          ? "No live channels match that search."
          : "No live channels found.";
      list.appendChild(empty);
      return;
    }

    const fragment = document.createDocumentFragment();
    for (const channel of matches.slice(0, 80)) {
      const row = document.createElement("div");
      row.className = "row";
      row.setAttribute("role", "listitem");

      const avatar = document.createElement("div");
      avatar.className = "avatar";
      avatar.textContent = (channel.displayName || channel.login).slice(0, 1);

      const info = document.createElement("div");
      info.className = "info";
      const name = document.createElement("div");
      name.className = "name";
      name.textContent = channel.displayName || channel.login;
      const meta = document.createElement("div");
      meta.className = "meta";
      meta.textContent = [channel.game, formatViewers(channel.viewers)]
        .filter(Boolean)
        .join(" · ");
      info.append(name, meta);

      const add = document.createElement("button");
      add.type = "button";
      add.className = "add";
      add.textContent = "Add";
      add.dataset.login = channel.login;
      add.disabled = channels.length >= maxChannels;

      row.append(avatar, info, add);
      fragment.appendChild(row);
    }
    list.appendChild(fragment);
  };

  const loadDirectory = async () => {
    if (directoryLoading) return;
    directoryLoading = true;
    directoryError = "";
    render();
    try {
      const data = await gql(DIRECTORY_QUERY, { first: 30 });
      const edges = data?.streams?.edges;
      allChannels = Array.isArray(edges)
        ? edges
            .map((edge) => edge.node)
            .filter(Boolean)
            .map(toChannel)
        : [];
      directoryLoaded = true;
    } catch (error) {
      directoryError = error instanceof Error ? error.message : String(error);
    } finally {
      directoryLoading = false;
      render();
    }
  };

  const lookupChannel = async (login) => {
    const key = login.toLowerCase();
    if (
      lookupCache.has(key) ||
      channels.some((channel) => channel.toLowerCase() === key)
    ) {
      return;
    }
    lookupCache.set(key, "pending");
    try {
      const data = await gql(CHANNEL_QUERY, { login: key });
      const user = data?.user;
      if (user && user.stream) {
        const channel = {
          login: user.login,
          displayName: user.displayName || user.login,
          game: user.stream.game?.name || "",
          viewers: user.stream.viewersCount || 0,
        };
        extraChannels.set(key, channel);
        lookupCache.set(key, channel);
      } else {
        lookupCache.set(key, "missing");
      }
    } catch {
      lookupCache.set(key, "missing");
    }
    if (panelOpen) render();
  };

  const openPanel = () => {
    panelOpen = true;
    hideButton();
    backdrop.hidden = false;
    query = "";
    search.value = "";
    render();
    if (!directoryLoaded && !directoryLoading) loadDirectory();
    window.setTimeout(() => search.focus(), 0);
  };

  const closePanel = () => {
    panelOpen = false;
    backdrop.hidden = true;
    clearTimeout(lookupTimer);
    search.blur();
  };

  const addChannel = (login) => {
    if (!login || channels.length >= maxChannels) return;
    if (channels.some((channel) => channel.toLowerCase() === login.toLowerCase())) {
      return;
    }
    if (!window.ipc) {
      status.textContent =
        "The client bridge is unavailable. Restart the app and try again.";
      status.classList.add("error");
      return;
    }
    window.ipc.postMessage(
      JSON.stringify({ type: "add_multi_stream_channel", channel: login }),
    );
    closePanel();
  };

  document.addEventListener("mousemove", showButton, { passive: true });
  document.addEventListener("mouseleave", () => {
    if (!panelOpen) hideButton();
  });
  window.addEventListener("blur", () => {
    if (!panelOpen) hideButton();
  });

  button.addEventListener("click", openPanel);
  close.addEventListener("click", closePanel);
  backdrop.addEventListener("click", (event) => {
    if (event.target === backdrop) closePanel();
  });
  search.addEventListener("input", () => {
    query = search.value;
    render();
    clearTimeout(lookupTimer);
    const candidate = query.trim();
    const key = candidate.toLowerCase();
    if (
      /^[a-zA-Z0-9_]{1,25}$/.test(candidate) &&
      !channels.some((channel) => channel.toLowerCase() === key) &&
      !allChannels.some((channel) => channel.login.toLowerCase() === key) &&
      !extraChannels.has(key)
    ) {
      lookupTimer = window.setTimeout(() => lookupChannel(candidate), 350);
    }
  });
  list.addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const add = target.closest("button[data-login]");
    if (!add) return;
    addChannel(add.dataset.login || "");
  });
  dialog.addEventListener("keydown", (event) => {
    event.stopPropagation();
    if (event.key === "Escape") {
      event.preventDefault();
      closePanel();
    } else if (event.key === "Enter" && event.target === search) {
      event.preventDefault();
      const first = list.querySelector("button[data-login]");
      if (first) addChannel(first.dataset.login || "");
    }
  });
  dialog.addEventListener("keyup", (event) => event.stopPropagation());
  dialog.addEventListener("keypress", (event) => event.stopPropagation());

  window.__twitchMultiStream = {
    __installed: true,
    max: maxChannels,
    get channels() {
      return channels.slice();
    },
    setChannels(nextChannels) {
      channels = Array.isArray(nextChannels)
        ? nextChannels.filter((channel) => typeof channel === "string")
        : [];
      if (panelOpen) render();
    },
  };

  const mount = () => {
    if (!document.documentElement) return false;
    if (!document.documentElement.contains(host)) {
      document.documentElement.appendChild(host);
    }
    return true;
  };

  if (!mount()) {
    const observer = new MutationObserver(() => {
      if (mount()) observer.disconnect();
    });
    observer.observe(document, { childList: true, subtree: true });
  } else {
    const observer = new MutationObserver(() => {
      if (document.documentElement && !document.documentElement.contains(host)) {
        document.documentElement.appendChild(host);
      }
    });
    observer.observe(document.documentElement, { childList: true });
  }
})();
