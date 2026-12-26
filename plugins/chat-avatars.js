(() => {
  "use strict";

  const CLIENT_ID = "kimne78kx3ncx6brgo4mv6wki5h1ko";
  const GRAPHQL_URL = "https://gql.twitch.tv/gql";
  const MESSAGE_SELECTOR =
    '[data-a-target="chat-line-message"][data-a-user]';
  const LOGIN_PATTERN = /^[a-z0-9_]{1,25}$/;
  const MAX_BATCH_SIZE = 15;
  const avatarCache = new Map();
  const waitingMessages = new Map();
  const pendingLogins = new Set();
  let flushTimer = null;
  let batchInProgress = false;

  function installStyles() {
    if (document.getElementById("twitch-client-chat-avatars-style")) return;

    const parent = document.head || document.documentElement;
    if (!parent) return;

    const style = document.createElement("style");
    style.id = "twitch-client-chat-avatars-style";
    style.textContent = `
      [data-a-target="chat-line-message"].twitch-client-chat-avatar-enabled {
        display: flex !important;
        align-items: flex-start !important;
        gap: 6px !important;
      }

      [data-a-target="chat-line-message"].twitch-client-chat-avatar-enabled
        > .twitch-client-chat-avatar-content {
        flex: 1 1 0%;
        min-width: 0;
      }

      .twitch-client-chat-avatar {
        display: block;
        flex: 0 0 24px;
        width: 24px;
        height: 24px;
        margin-top: 2px;
        border: 1px solid var(--color-border-base, #2a4262);
        border-radius: 50%;
        object-fit: cover;
        background: var(--color-background-alt-2, #15243b);
      }
    `;
    parent.appendChild(style);
  }

  function addAvatar(message, src) {
    if (!message.isConnected || message.querySelector(":scope > .twitch-client-chat-avatar")) {
      return;
    }

    const content = message.firstElementChild;
    if (!content) return;

    const avatar = document.createElement("img");
    avatar.className = "twitch-client-chat-avatar";
    avatar.alt = "";
    avatar.setAttribute("aria-hidden", "true");
    avatar.width = 24;
    avatar.height = 24;
    avatar.loading = "lazy";
    avatar.decoding = "async";
    avatar.referrerPolicy = "no-referrer";
    avatar.src = src;

    message.classList.add("twitch-client-chat-avatar-enabled");
    content.classList.add("twitch-client-chat-avatar-content");
    message.insertBefore(avatar, content);
  }

  function scheduleBatch() {
    if (flushTimer !== null || batchInProgress) return;

    flushTimer = window.setTimeout(() => {
      flushTimer = null;
      void fetchBatch();
    }, 100);
  }

  async function fetchBatch() {
    const logins = [...pendingLogins].slice(0, MAX_BATCH_SIZE);
    if (!logins.length || batchInProgress) return;

    for (const login of logins) pendingLogins.delete(login);
    batchInProgress = true;

    try {
      const users = logins
        .map(
          (login, index) =>
            `u${index}: user(login: "${login}") { profileImageURL(width: 70) }`,
        )
        .join("\n");
      const response = await window.fetch(GRAPHQL_URL, {
        method: "POST",
        credentials: "omit",
        headers: {
          "Client-ID": CLIENT_ID,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ query: `query ChatAvatars { ${users} }` }),
      });

      if (!response.ok) {
        throw new Error(`Twitch returned HTTP ${response.status}`);
      }

      const payload = await response.json();
      if (payload.errors?.length) {
        throw new Error("Twitch returned errors for the profile picture query");
      }

      logins.forEach((login, index) => {
        const value = payload.data?.[`u${index}`]?.profileImageURL;
        let src = null;
        if (typeof value === "string") {
          const url = new URL(value);
          if (url.protocol === "https:" && url.hostname === "static-cdn.jtvnw.net") {
            src = url.href;
          }
        }

        avatarCache.set(login, src);
        const messages = waitingMessages.get(login);
        if (src && messages) {
          for (const message of messages) addAvatar(message, src);
        }
        waitingMessages.delete(login);
      });
    } catch (error) {
      console.warn("[Twitch client chat avatars] Could not load profile pictures.", error);
      for (const login of logins) {
        avatarCache.set(login, null);
        waitingMessages.delete(login);
      }
    } finally {
      batchInProgress = false;
      if (pendingLogins.size) scheduleBatch();
    }
  }

  function processMessage(message) {
    const login = message.getAttribute("data-a-user")?.toLowerCase() || "";
    if (!LOGIN_PATTERN.test(login)) return;

    if (avatarCache.has(login)) {
      const src = avatarCache.get(login);
      if (src) addAvatar(message, src);
      return;
    }

    if (!waitingMessages.has(login)) waitingMessages.set(login, new Set());
    waitingMessages.get(login).add(message);
    pendingLogins.add(login);
    scheduleBatch();
  }

  function processNode(node) {
    if (!(node instanceof Element)) return;

    const messages = new Set();
    if (node.matches(MESSAGE_SELECTOR)) messages.add(node);
    const parentMessage = node.closest(MESSAGE_SELECTOR);
    if (parentMessage) messages.add(parentMessage);
    node.querySelectorAll(MESSAGE_SELECTOR).forEach((message) => messages.add(message));
    for (const message of messages) processMessage(message);
  }

  installStyles();
  const observer = new MutationObserver((records) => {
    installStyles();
    for (const record of records) {
      for (const node of record.addedNodes) processNode(node);
    }
  });
  observer.observe(document, { childList: true, subtree: true });

  if (document.documentElement) processNode(document.documentElement);
})();
