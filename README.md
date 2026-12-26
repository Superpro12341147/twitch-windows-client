# Twitch Windows Client

A lightweight Rust desktop shell that opens the official Twitch website in a
native Windows window. Twitch provides the browsing, streaming, chat, and
account features; the client does not require developer-provided Twitch API
credentials.

## Requirements

- Windows 10 or later with the Microsoft Edge WebView2 Runtime
- Rust stable with the MSVC toolchain
- Visual Studio C++ Build Tools

## Themes and plugins

Use **Client settings** in Twitch's top navigation bar to choose a theme and
enable or disable plugins. Changes restart the Twitch page to take effect; your
WebView2 sign-in profile is preserved.

Custom themes are `.css` files in
`%LOCALAPPDATA%\TwitchWindowsClient\themes`. The bundled blue theme
(`simpleblue.css`) is installed automatically. Bundled `.js` plugins and
`.css` themes are installed and discovered automatically; plugins remain
disabled until enabled in Client settings, and themes remain selectable there.
Custom plugins are `.js` files in
`%LOCALAPPDATA%\TwitchWindowsClient\plugins`.

Use **Picture-in-Picture** in Client settings to pop the playing video out into
WebView2's native floating video window. It stays above other windows and
provides the browser's built-in Picture-in-Picture controls.

Use **Pop out current stream** in Client settings on a channel page to open a
draggable, always-on-top mini player.

Open a Twitch channel and enter 1-3 other comma-separated channel names in the
multi-stream field to show them together in the same window. The open channel
is included automatically. Streams play beside a shared chat panel whose tabs
switch between channel chats. Choose a grid, side-by-side, or stacked layout
from the layout menu; drag chat tabs to reorder their corresponding streams.
Only one stream can play audio at a time: unmuting a stream mutes the others.
Use the always-visible **Mute/Unmute** button above each player even when
Twitch's player controls are hidden. Hover over a stream to reveal its close
button and an **Add channel** button. Search the live channel directory to add
another stream (up to four). Choose **Back to Twitch** to return to the
original page and resume its playback.

Press **F12** or choose **Inspect page** in Client settings to open Developer
Tools. The console logs a warning because DevTools can inspect page content and
your signed-in session. Do not copy or share cookies or tokens.

The built-in **Resource limiter** plugin can apply CPU and RAM caps to the
Windows client process through Client settings. It is installed automatically
in `%LOCALAPPDATA%\TwitchWindowsClient\plugins` and may be enabled or disabled
like other plugins. WebView2 child processes may remain outside the client
process job.

The built-in **Chat avatars** plugin shows public profile pictures next to
chat messages. It can be enabled or disabled in Client settings and looks up
public Twitch usernames through Twitch's own GraphQL endpoint without sending
the signed-in session.

Plugins execute as Twitch page scripts and may act through your signed-in
session, so only enable code you trust. Themes are CSS-only but can still load
remote resources; use trusted stylesheets. The app does not expose Twitch
credentials to native code or add its own token store. Keep your Windows
account protected and use device encryption such as BitLocker when appropriate.
