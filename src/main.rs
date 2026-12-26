#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
include!(concat!(env!("OUT_DIR"), "/bundled_assets.rs"));

#[cfg(target_os = "windows")]
fn main() {
    if let Err(error) = run() {
        show_error(&error.to_string());
        std::process::exit(1);
    }
}

#[cfg(target_os = "windows")]
fn show_error(message: &str) {
    use windows::{
        core::PCWSTR,
        Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK},
    };

    let message: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "Twitch Windows Client"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(message.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(target_os = "windows")]
struct ComUninitialize;

#[cfg(target_os = "windows")]
impl Drop for ComUninitialize {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    }
}

#[cfg(target_os = "windows")]
fn create_start_menu_shortcut() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, fs, io, os::windows::ffi::OsStrExt, path::PathBuf};
    use windows::{
        core::{Interface, PCWSTR},
        Win32::{
            System::Com::{
                CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER,
                COINIT_APARTMENTTHREADED,
            },
            UI::Shell::{IShellLinkW, ShellLink},
        },
    };

    let app_data = env::var_os("APPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "APPDATA is not set"))?;
    let programs = PathBuf::from(app_data).join("Microsoft\\Windows\\Start Menu\\Programs");
    fs::create_dir_all(&programs)?;
    let shortcut_path = programs.join("Twitch Windows Client.lnk");
    let executable = env::current_exe()?;
    let working_directory = executable.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Executable has no parent directory",
        )
    })?;
    let executable_wide: Vec<u16> = executable
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let working_directory_wide: Vec<u16> = working_directory
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let description: Vec<u16> = "Lightweight Twitch desktop client"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let shortcut_wide: Vec<u16> = shortcut_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _com = ComUninitialize;
        let shell_link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shell_link.SetPath(PCWSTR(executable_wide.as_ptr()))?;
        shell_link.SetWorkingDirectory(PCWSTR(working_directory_wide.as_ptr()))?;
        shell_link.SetDescription(PCWSTR(description.as_ptr()))?;
        shell_link.SetIconLocation(PCWSTR(executable_wide.as_ptr()), 0)?;
        let persist_file: IPersistFile = shell_link.cast()?;
        persist_file.Save(PCWSTR(shortcut_wide.as_ptr()), true)?;
    }

    Ok(())
}

#[cfg(target_os = "windows")]
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum UiMessage {
    SetPlugin {
        name: String,
        enabled: bool,
    },
    SetTheme {
        name: Option<String>,
    },
    SetResourceLimits {
        cpu_percent: Option<u32>,
        ram_mb: Option<u32>,
    },
    OpenMultiStream {
        channels: Vec<String>,
    },
    OpenDevTools,
}

#[cfg(target_os = "windows")]
#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
#[serde(default)]
struct Settings {
    plugins: std::collections::BTreeSet<String>,
    theme: Option<String>,
    resource_cpu_percent: Option<u32>,
    resource_ram_mb: Option<u32>,
}

#[cfg(target_os = "windows")]
struct Plugin {
    filename: String,
    source: String,
}

#[cfg(target_os = "windows")]
struct Theme {
    filename: String,
    source: String,
}

#[cfg(target_os = "windows")]
const MIN_MULTI_STREAM_CHANNELS: usize = 2;

#[cfg(target_os = "windows")]
const MAX_MULTI_STREAM_CHANNELS: usize = 4;

#[cfg(target_os = "windows")]
const PREVIOUS_AD_BLOCKER_FINGERPRINTS: [u64; 2] = [0x16fc_6617_39f1_92d2, 0xd72e_1962_0978_d9a9];

#[cfg(target_os = "windows")]
const PREVIOUS_SIMPLEBLUE_FINGERPRINTS: [u64; 1] = [0x166a_cd61_c726_949c];

#[cfg(target_os = "windows")]
#[derive(Clone)]
enum AppEvent {
    ReloadSettings,
    OpenMultiStream(Vec<String>),
    AddMultiStreamChannel {
        channel: String,
    },
    SelectMultiStreamChat {
        channel: String,
    },
    CloseMultiStreamChannel {
        channel: String,
    },
    SetMultiStreamAudio {
        channel: String,
        audible: bool,
        user_action: bool,
    },
    MultiStreamAudioReady {
        channel: String,
    },
    SetMultiStreamLayout(MultiStreamLayoutMode),
    ReorderMultiStreamChannels(Vec<String>),
    ExitMultiStream,
    OpenDevTools,
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum MultiStreamLayoutMode {
    Grid,
    Horizontal,
    Vertical,
}

#[cfg(target_os = "windows")]
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MultiStreamMessage {
    AddMultiStreamChannel {
        channel: String,
    },
    SelectMultiStreamChat {
        channel: String,
    },
    CloseMultiStreamChannel {
        channel: String,
    },
    SetMultiStreamAudio {
        channel: String,
        audible: bool,
        #[serde(default)]
        user_action: bool,
    },
    MultiStreamAudioReady {
        channel: String,
    },
    SetMultiStreamLayout {
        layout: MultiStreamLayoutMode,
    },
    ReorderMultiStreamChannels {
        channels: Vec<String>,
    },
    ExitMultiStream,
}

#[cfg(target_os = "windows")]
struct StreamView {
    channel: String,
    webview: wry::WebView,
}

#[cfg(target_os = "windows")]
struct ChatView {
    channel: String,
    webview: wry::WebView,
}

#[cfg(target_os = "windows")]
struct MultiStreamView {
    streams: Vec<StreamView>,
    chats: Vec<ChatView>,
    chat_tabs: wry::WebView,
    active_chat: String,
    active_audio: Option<String>,
    layout: MultiStreamLayoutMode,
}

#[cfg(target_os = "windows")]
impl MultiStreamView {
    fn channels(&self) -> Vec<String> {
        self.streams
            .iter()
            .map(|stream| stream.channel.clone())
            .collect()
    }
}

#[cfg(target_os = "windows")]
fn send_multi_stream_event(
    proxy: &tao::event_loop::EventLoopProxy<AppEvent>,
    event: AppEvent,
    action: &str,
) {
    if let Err(error) = proxy.send_event(event) {
        show_error(&format!("{action}: {error}"));
    }
}

#[cfg(target_os = "windows")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, fs, io, path::PathBuf};
    use tao::{
        event::{ElementState, Event, WindowEvent},
        event_loop::{ControlFlow, EventLoopBuilder},
        keyboard::KeyCode,
        window::{Icon, WindowBuilder},
    };
    use wry::WebContext;

    let local_app_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set"))?;
    let app_data_dir = PathBuf::from(local_app_data).join("TwitchWindowsClient");
    fs::create_dir_all(&app_data_dir)?;

    let webview_data_dir = app_data_dir.join("WebView2");
    fs::create_dir_all(&webview_data_dir)?;
    let plugins_dir = app_data_dir.join("plugins");
    let themes_dir = app_data_dir.join("themes");
    fs::create_dir_all(&plugins_dir)?;
    ensure_example(
        &plugins_dir,
        "resource-limiter.js",
        include_str!("../assets/resource-limiter.js"),
    )?;
    for (filename, source) in BUNDLED_PLUGINS {
        if *filename == "ad-blocker.js" {
            update_bundled_example(
                &plugins_dir,
                filename,
                source,
                &PREVIOUS_AD_BLOCKER_FINGERPRINTS,
            )?;
        } else {
            ensure_example(&plugins_dir, filename, source)?;
        }
    }
    for (filename, source) in BUNDLED_THEMES {
        if *filename == "simpleblue.css" {
            update_bundled_example(
                &themes_dir,
                filename,
                source,
                &PREVIOUS_SIMPLEBLUE_FINGERPRINTS,
            )?;
        } else {
            ensure_example(&themes_dir, filename, source)?;
        }
    }
    create_start_menu_shortcut()?;

    let settings_path = app_data_dir.join("settings.json");
    let settings = load_settings(&settings_path)?;
    apply_resource_limits(settings.resource_cpu_percent, settings.resource_ram_mb)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let plugins = load_plugins(&plugins_dir)?;
    let themes = load_themes(&themes_dir)?;

    let mut event_loop_builder = EventLoopBuilder::with_user_event();
    let event_loop = event_loop_builder.build();
    let window_icon = Icon::from_rgba(
        include_bytes!("../assets/twitch-client.rgba").to_vec(),
        64,
        64,
    )?;
    let window = WindowBuilder::new()
        .with_title("Twitch")
        .with_window_icon(Some(window_icon))
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(800.0, 500.0))
        .build(&event_loop)?;

    let mut web_context = WebContext::new(Some(webview_data_dir));
    let proxy = event_loop.create_proxy();
    let mut webview = Some(build_webview(
        &window,
        &mut web_context,
        &plugins,
        &themes,
        &settings,
        &settings_path,
        proxy.clone(),
    )?);
    let mut multi_stream = None::<MultiStreamView>;

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(AppEvent::ReloadSettings) => {
                if multi_stream.take().is_some() {
                    if let Some(main_webview) = webview.as_ref() {
                        if let Err(error) = main_webview
                            .set_visible(true)
                            .and_then(|()| main_webview.evaluate_script(RESUME_MAIN_PLAYER_SCRIPT))
                        {
                            show_error(&format!("Could not restore the Twitch player: {error}"));
                        }
                    }
                }
                let settings = match load_settings(&settings_path) {
                    Ok(settings) => settings,
                    Err(error) => {
                        show_error(&format!("Could not load client settings: {error}"));
                        return;
                    }
                };
                webview.take();
                match build_webview(
                    &window,
                    &mut web_context,
                    &plugins,
                    &themes,
                    &settings,
                    &settings_path,
                    proxy.clone(),
                ) {
                    Ok(updated_webview) => webview = Some(updated_webview),
                    Err(error) => {
                        show_error(&format!("Could not reload Twitch: {error}"));
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            Event::UserEvent(AppEvent::OpenMultiStream(channels)) if multi_stream.is_none() => {
                let Some(main_webview) = webview.as_ref() else {
                    show_error("Could not hide the Twitch page for multi-stream.");
                    return;
                };
                if let Err(error) = main_webview.evaluate_script(PAUSE_MAIN_PLAYER_SCRIPT) {
                    show_error(&format!("Could not pause the Twitch player: {error}"));
                    return;
                }
                if let Err(error) = main_webview.set_visible(false) {
                    let restore_result = main_webview
                        .set_visible(true)
                        .and_then(|()| main_webview.evaluate_script(RESUME_MAIN_PLAYER_SCRIPT));
                    if let Err(restore_error) = restore_result {
                        show_error(&format!(
                            "Could not switch to multi-stream: {error}. Could not restore Twitch playback: {restore_error}"
                        ));
                    } else {
                        show_error(&format!("Could not switch to multi-stream: {error}"));
                    }
                    return;
                }
                match build_multi_stream_view(
                    &window,
                    &mut web_context,
                    &plugins,
                    &settings,
                    proxy.clone(),
                    &channels,
                ) {
                    Ok(view) => multi_stream = Some(view),
                    Err(error) => {
                        let restore_result = main_webview
                            .set_visible(true)
                            .and_then(|()| main_webview.evaluate_script(RESUME_MAIN_PLAYER_SCRIPT));
                        if let Err(restore_error) = restore_result {
                            show_error(&format!(
                                "Could not restore Twitch after opening multi-stream: {restore_error}"
                            ));
                        }
                        show_error(&format!("Could not open the multi-stream view: {error}"));
                    }
                }
            }
            Event::UserEvent(AppEvent::OpenMultiStream(_)) => {}
            Event::UserEvent(AppEvent::AddMultiStreamChannel { channel }) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !can_add_multi_stream_channel(&view.channels(), &channel) {
                    return;
                }
                match add_multi_stream_channel(
                    &window,
                    &mut web_context,
                    &plugins,
                    &settings,
                    proxy.clone(),
                    view,
                    &channel,
                ) {
                    Ok(()) => {
                        view.active_chat = channel;
                        if let Err(error) = refresh_multi_stream_view(&window, view) {
                            show_error(&format!("Could not update the multi-stream view: {error}"));
                        }
                    }
                    Err(error) => {
                        show_error(&format!("Could not add the Twitch channel: {error}"));
                    }
                }
            }
            Event::UserEvent(AppEvent::SelectMultiStreamChat { channel }) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !view
                    .channels()
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&channel))
                {
                    return;
                }
                view.active_chat = channel;
                if let Err(error) = apply_chat_visibility(view)
                    .and_then(|()| update_multistream_chat_tabs(view))
                    .and_then(|()| focus_active_chat(view))
                {
                    show_error(&format!("Could not switch the multi-stream chat: {error}"));
                }
            }
            Event::UserEvent(AppEvent::CloseMultiStreamChannel { channel }) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !view
                    .channels()
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&channel))
                {
                    return;
                }
                close_multi_stream_channel(view, &channel);
                if view.streams.is_empty() {
                    multi_stream.take();
                    if let Some(main_webview) = webview.as_ref() {
                        if let Err(error) = main_webview
                            .set_visible(true)
                            .and_then(|()| main_webview.evaluate_script(RESUME_MAIN_PLAYER_SCRIPT))
                        {
                            show_error(&format!("Could not restore the Twitch player: {error}"));
                        }
                    }
                } else if let Err(error) = refresh_multi_stream_view(&window, view) {
                    show_error(&format!("Could not update the multi-stream view: {error}"));
                }
            }
            Event::UserEvent(AppEvent::SetMultiStreamAudio {
                channel,
                audible,
                user_action,
            }) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !view
                    .channels()
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&channel))
                {
                    return;
                }
                let next_active_audio = next_multi_stream_audio_focus(
                    view.active_audio.as_deref(),
                    &channel,
                    audible,
                    user_action,
                );
                if view.active_audio == next_active_audio {
                    return;
                }
                view.active_audio = next_active_audio;
                if let Err(error) = sync_multi_stream_audio(view) {
                    show_error(&format!("Could not update stream audio: {error}"));
                }
            }
            Event::UserEvent(AppEvent::MultiStreamAudioReady { channel }) => {
                let Some(view) = multi_stream.as_ref() else {
                    return;
                };
                if view
                    .channels()
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&channel))
                {
                    if let Err(error) = sync_multi_stream_audio(view) {
                        show_error(&format!("Could not update stream audio: {error}"));
                    }
                }
            }
            Event::UserEvent(AppEvent::SetMultiStreamLayout(layout)) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !supports_multi_stream_layout(layout, view.streams.len()) {
                    return;
                }
                view.layout = layout;
                if let Err(error) = refresh_multi_stream_view(&window, view) {
                    show_error(&format!("Could not change the multi-stream layout: {error}"));
                }
            }
            Event::UserEvent(AppEvent::ReorderMultiStreamChannels(channels)) => {
                let Some(view) = multi_stream.as_mut() else {
                    return;
                };
                if !is_valid_multi_stream_reordering(&view.channels(), &channels) {
                    return;
                }
                view.streams.sort_by_key(|stream| {
                    channels
                        .iter()
                        .position(|channel| channel.eq_ignore_ascii_case(&stream.channel))
                });
                view.chats.sort_by_key(|chat| {
                    channels
                        .iter()
                        .position(|channel| channel.eq_ignore_ascii_case(&chat.channel))
                });
                if let Err(error) = refresh_multi_stream_view(&window, view) {
                    show_error(&format!("Could not rearrange multi-stream players: {error}"));
                }
            }
            Event::UserEvent(AppEvent::ExitMultiStream) => {
                if multi_stream.take().is_some() {
                    if let Some(main_webview) = webview.as_ref() {
                        if let Err(error) = main_webview
                            .set_visible(true)
                            .and_then(|()| main_webview.evaluate_script(RESUME_MAIN_PLAYER_SCRIPT))
                        {
                            show_error(&format!("Could not restore the Twitch player: {error}"));
                        }
                    }
                }
            }
            Event::UserEvent(AppEvent::OpenDevTools) => {
                if let Some(webview) = webview.as_ref() {
                    webview.open_devtools();
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::KeyboardInput { event, .. },
                ..
            } if event.state == ElementState::Pressed && event.physical_key == KeyCode::F12 => {
                if window_id == window.id() {
                    if let Some(view) = multi_stream.as_ref() {
                        if let Some(stream) = view.streams.first() {
                            stream.webview.open_devtools();
                        }
                    } else if let Some(webview) = webview.as_ref() {
                        webview.open_devtools();
                    }
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Resized(size),
                ..
            } => {
                if window_id == window.id() {
                    if let Some(view) = multi_stream.as_ref() {
                        if let Err(error) = layout_player_webviews(&window, view, size) {
                            show_error(&format!("Could not resize Twitch players: {error}"));
                        }
                    }
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window_id == window.id() {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}

#[cfg(target_os = "windows")]
fn build_webview(
    window: &tao::window::Window,
    web_context: &mut wry::WebContext,
    plugins: &[Plugin],
    themes: &[Theme],
    settings: &Settings,
    settings_path: &std::path::Path,
    proxy: tao::event_loop::EventLoopProxy<AppEvent>,
) -> Result<wry::WebView, Box<dyn std::error::Error>> {
    use std::collections::BTreeSet;
    use wry::WebViewBuilder;

    let plugin_names = plugins
        .iter()
        .map(|plugin| plugin.filename.clone())
        .collect::<Vec<_>>();
    let theme_names = themes
        .iter()
        .map(|theme| theme.filename.clone())
        .collect::<Vec<_>>();
    let config = serde_json::json!({
        "plugins": plugin_names,
        "themes": theme_names,
        "settings": {
            "plugins": settings.plugins.iter().collect::<Vec<_>>(),
            "theme": settings.theme,
            "resource_cpu_percent": settings.resource_cpu_percent,
            "resource_ram_mb": settings.resource_ram_mb,
        }
    });
    let settings_script = format!(
        "(() => {{\n\
            if (window.top !== window) return;\n\
            if (location.hostname !== 'twitch.tv' && !location.hostname.endsWith('.twitch.tv')) return;\n\
            console.warn('[Twitch Windows Client] Developer tools can inspect page content and your signed-in session. Keep cookies and tokens private.');\n\
            window.__twitchClientConfig = {config};\n\
            {ui}\n\
        }})();",
        config = config,
        ui = include_str!("../assets/settings.js"),
    );

    let mut builder = WebViewBuilder::new_with_web_context(web_context)
        .with_devtools(true)
        .with_initialization_script(settings_script);
    for plugin in plugins
        .iter()
        .filter(|plugin| settings.plugins.contains(&plugin.filename))
    {
        let script = format!(
            "(() => {{\n\
                if (window.top !== window) return;\n\
                if (location.hostname !== 'twitch.tv' && !location.hostname.endsWith('.twitch.tv')) return;\n\
                {source}\n\
            }})();",
            source = plugin.source,
        );
        builder = builder.with_initialization_script(script);
    }

    if let Some(theme) = settings
        .theme
        .as_ref()
        .and_then(|name| themes.iter().find(|theme| &theme.filename == name))
    {
        let css = serde_json::to_string(&theme.source)?;
        builder = builder.with_initialization_script(format!(
            "(() => {{\n\
                if (window.top !== window) return;\n\
                if (location.hostname !== 'twitch.tv' && !location.hostname.endsWith('.twitch.tv')) return;\n\
                const install = () => {{\n\
                    const parent = document.head || document.documentElement;\n\
                    if (!parent) return false;\n\
                    if (document.getElementById('twitch-client-theme')) return true;\n\
                    const style = document.createElement('style');\n\
                    style.id = 'twitch-client-theme';\n\
                    style.textContent = {css};\n\
                    parent.appendChild(style);\n\
                    return true;\n\
                }};\n\
                const observer = new MutationObserver(() => {{ if (install()) observer.disconnect(); }});\n\
                observer.observe(document, {{ childList: true, subtree: true }});\n\
                if (install()) observer.disconnect();\n\
            }})();"
        ));
    }

    let settings_path = settings_path.to_path_buf();
    let valid_plugins = plugin_names.into_iter().collect::<BTreeSet<_>>();
    let valid_themes = theme_names.into_iter().collect::<BTreeSet<_>>();
    let builder = builder.with_ipc_handler(move |request| {
        let Some(host) = request.uri().host() else {
            return;
        };
        let trusted_origin = request.uri().scheme_str() == Some("https")
            && (host == "twitch.tv" || host.ends_with(".twitch.tv"));
        if !trusted_origin {
            return;
        }

        let Ok(message) = serde_json::from_str::<UiMessage>(request.body()) else {
            return;
        };
        match &message {
            UiMessage::OpenMultiStream { channels } => {
                if !are_valid_multi_stream_channels(channels) {
                    show_error("Enter 2-4 unique Twitch channel names using letters, numbers, and underscores.");
                    return;
                }
                if let Err(error) = proxy.send_event(AppEvent::OpenMultiStream(channels.clone())) {
                    show_error(&format!("Could not open the multi-stream view: {error}"));
                }
                return;
            }
            UiMessage::OpenDevTools => {
                if let Err(error) = proxy.send_event(AppEvent::OpenDevTools) {
                    show_error(&format!("Could not open Developer Tools: {error}"));
                }
                return;
            }
            UiMessage::SetResourceLimits { .. } => {}
            _ => {}
        }
        let mut settings = match load_settings(&settings_path) {
            Ok(settings) => settings,
            Err(error) => {
                show_error(&format!("Could not load client settings: {error}"));
                return;
            }
        };

        if !apply_ui_message(&mut settings, message, &valid_plugins, &valid_themes) {
            return;
        }

        if let Err(error) = save_settings(&settings_path, &settings) {
            show_error(&format!("Could not save client settings: {error}"));
            return;
        }
        if let Err(error) = proxy.send_event(AppEvent::ReloadSettings) {
            show_error(&format!("Could not apply client settings: {error}"));
        }
    });

    let webview = builder.build(window)?;
    webview.load_url("https://www.twitch.tv/")?;
    Ok(webview)
}

#[cfg(target_os = "windows")]
const PAUSE_MAIN_PLAYER_SCRIPT: &str = "(() => {\n\
    window.__twitchMultiStreamPlayback = [...document.querySelectorAll('video')].map(video => ({\n\
        video, muted: video.muted, volume: video.volume, wasPlaying: !video.paused && !video.ended\n\
    }));\n\
    window.__twitchMultiStreamPlayback.forEach(({ video }) => video.pause());\n\
})();";

#[cfg(target_os = "windows")]
const RESUME_MAIN_PLAYER_SCRIPT: &str = "(() => {\n\
    const playback = window.__twitchMultiStreamPlayback || [];\n\
    delete window.__twitchMultiStreamPlayback;\n\
    for (const { video, muted, volume, wasPlaying } of playback) {\n\
        if (!video.isConnected) continue;\n\
        video.muted = muted;\n\
        video.volume = volume;\n\
        if (wasPlaying) {\n\
            const result = video.play();\n\
            if (result && typeof result.catch === 'function') {\n\
                result.catch(error => console.warn('Could not resume Twitch playback:', error));\n\
            }\n\
        }\n\
    }\n\
})();";

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
struct Area {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
struct MultiStreamLayout {
    grid: Area,
    chat_tabs: Area,
    chat: Area,
    gap: u32,
}

#[cfg(target_os = "windows")]
struct StreamWebViewContext<'a> {
    window: &'a tao::window::Window,
    plugins: &'a [Plugin],
    settings: &'a Settings,
    proxy: tao::event_loop::EventLoopProxy<AppEvent>,
}

#[cfg(target_os = "windows")]
fn build_multi_stream_view(
    window: &tao::window::Window,
    web_context: &mut wry::WebContext,
    plugins: &[Plugin],
    settings: &Settings,
    proxy: tao::event_loop::EventLoopProxy<AppEvent>,
    channels: &[String],
) -> Result<MultiStreamView, Box<dyn std::error::Error>> {
    let size = window.inner_size();
    let layout = multi_stream_layout(size.width, size.height, window.scale_factor());
    let stream_context = StreamWebViewContext {
        window,
        plugins,
        settings,
        proxy: proxy.clone(),
    };

    let active_audio = channels.first().cloned();
    let mut streams = Vec::with_capacity(channels.len());
    for (index, channel) in channels.iter().enumerate() {
        let webview = create_stream_webview(
            &stream_context,
            web_context,
            channels,
            channel,
            stream_bounds(
                index,
                channels.len(),
                layout.grid,
                layout.gap,
                MultiStreamLayoutMode::Grid,
            ),
            active_audio.as_deref(),
            index > 0,
        )?;
        streams.push(StreamView {
            channel: channel.clone(),
            webview,
        });
    }

    let mut chats = Vec::with_capacity(channels.len());
    for channel in channels {
        let webview = create_chat_webview(window, web_context, channel, rect(layout.chat))?;
        webview.set_visible(false)?;
        chats.push(ChatView {
            channel: channel.clone(),
            webview,
        });
    }

    let active_chat = channels.first().cloned().unwrap_or_default();
    let chat_tabs = create_chat_tabs_webview(
        window,
        web_context,
        channels,
        &active_chat,
        MultiStreamLayoutMode::Grid,
        rect(layout.chat_tabs),
        proxy,
    )?;

    let view = MultiStreamView {
        streams,
        chats,
        chat_tabs,
        active_chat,
        active_audio,
        layout: MultiStreamLayoutMode::Grid,
    };
    apply_chat_visibility(&view)?;
    focus_active_chat(&view)?;
    Ok(view)
}

#[cfg(target_os = "windows")]
fn create_stream_webview(
    context: &StreamWebViewContext<'_>,
    web_context: &mut wry::WebContext,
    channels: &[String],
    channel: &str,
    bounds: wry::Rect,
    active_audio: Option<&str>,
    muted: bool,
) -> Result<wry::WebView, Box<dyn std::error::Error>> {
    use wry::WebViewBuilder;

    let config = serde_json::json!({
        "channel": channel,
        "channels": channels,
        "activeAudio": active_audio,
        "max": MAX_MULTI_STREAM_CHANNELS,
    });
    let settings_script = format!(
        "(() => {{\n\
            if (window.top !== window) return;\n\
            if (location.hostname !== 'twitch.tv' && !location.hostname.endsWith('.twitch.tv')) return;\n\
            console.warn('[Twitch Windows Client] Developer tools can inspect page content and your signed-in session. Keep cookies and tokens private.');\n\
            window.__twitchMultiStream = {config};\n\
            {ui}\n\
        }})();",
        config = config,
        ui = include_str!("../assets/multistream-player.js"),
    );

    let audio_config = serde_json::json!({
        "channel": channel,
        "muted": muted,
    });
    let mut builder = WebViewBuilder::new_with_web_context(web_context)
        .with_devtools(true)
        .with_bounds(bounds)
        .with_initialization_script(settings_script)
        .with_initialization_script(format!(
            "window.__twitchMultiStreamAudio = {audio_config};\n{}",
            include_str!("../assets/multistream-audio.js"),
        ));

    for plugin in context
        .plugins
        .iter()
        .filter(|plugin| context.settings.plugins.contains(&plugin.filename))
    {
        builder = builder.with_initialization_script(format!(
            "(() => {{\n\
                if (window.top !== window) return;\n\
                if (location.hostname !== 'twitch.tv' && !location.hostname.endsWith('.twitch.tv')) return;\n\
                {source}\n\
            }})();",
            source = plugin.source,
        ));
    }

    let proxy = context.proxy.clone();
    let builder = builder.with_ipc_handler(move |request| {
        let Some(host) = request.uri().host() else {
            return;
        };
        let trusted_origin = request.uri().scheme_str() == Some("https")
            && (host == "twitch.tv" || host.ends_with(".twitch.tv"));
        if !trusted_origin {
            return;
        }
        let Ok(message) = serde_json::from_str::<MultiStreamMessage>(request.body()) else {
            return;
        };
        match message {
            MultiStreamMessage::AddMultiStreamChannel { channel } => {
                if !is_valid_channel_name(&channel) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::AddMultiStreamChannel { channel },
                    "Could not add the stream",
                );
            }
            MultiStreamMessage::SelectMultiStreamChat { channel } => {
                if !is_valid_channel_name(&channel) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::SelectMultiStreamChat { channel },
                    "Could not switch chats",
                );
            }
            MultiStreamMessage::CloseMultiStreamChannel { channel } => {
                if !is_valid_channel_name(&channel) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::CloseMultiStreamChannel { channel },
                    "Could not close the stream",
                );
            }
            MultiStreamMessage::SetMultiStreamAudio {
                channel,
                audible,
                user_action,
            } => {
                if !is_valid_channel_name(&channel) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::SetMultiStreamAudio {
                        channel,
                        audible,
                        user_action,
                    },
                    "Could not update stream audio",
                );
            }
            MultiStreamMessage::MultiStreamAudioReady { channel } => {
                if !is_valid_channel_name(&channel) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::MultiStreamAudioReady { channel },
                    "Could not synchronize stream audio",
                );
            }
            MultiStreamMessage::SetMultiStreamLayout { layout } => {
                send_multi_stream_event(
                    &proxy,
                    AppEvent::SetMultiStreamLayout(layout),
                    "Could not change the stream layout",
                );
            }
            MultiStreamMessage::ReorderMultiStreamChannels { channels } => {
                if !are_valid_reordered_channel_names(&channels) {
                    return;
                }
                send_multi_stream_event(
                    &proxy,
                    AppEvent::ReorderMultiStreamChannels(channels),
                    "Could not rearrange streams",
                );
            }
            MultiStreamMessage::ExitMultiStream => {
                send_multi_stream_event(
                    &proxy,
                    AppEvent::ExitMultiStream,
                    "Could not return to Twitch",
                );
            }
        }
    });

    let webview = builder.build_as_child(context.window)?;
    webview.load_url(&multi_stream_player_url(channel, muted))?;
    Ok(webview)
}

#[cfg(target_os = "windows")]
fn multi_stream_player_url(channel: &str, muted: bool) -> String {
    format!(
        "https://player.twitch.tv/?channel={channel}&parent=www.twitch.tv&autoplay=true&muted={muted}"
    )
}

#[cfg(target_os = "windows")]
fn create_chat_webview(
    window: &tao::window::Window,
    web_context: &mut wry::WebContext,
    channel: &str,
    bounds: wry::Rect,
) -> Result<wry::WebView, Box<dyn std::error::Error>> {
    use wry::WebViewBuilder;

    let webview = WebViewBuilder::new_with_web_context(web_context)
        .with_devtools(true)
        .with_bounds(bounds)
        .with_background_color((24, 24, 37, 255))
        .build_as_child(window)?;
    webview.load_url(&format!("https://www.twitch.tv/popout/{channel}/chat"))?;
    Ok(webview)
}

#[cfg(target_os = "windows")]
fn create_chat_tabs_webview(
    window: &tao::window::Window,
    web_context: &mut wry::WebContext,
    channels: &[String],
    active: &str,
    layout: MultiStreamLayoutMode,
    bounds: wry::Rect,
    proxy: tao::event_loop::EventLoopProxy<AppEvent>,
) -> Result<wry::WebView, Box<dyn std::error::Error>> {
    use wry::WebViewBuilder;

    let state = serde_json::json!({
        "channels": channels,
        "active": active,
        "layout": layout,
    });
    let builder = WebViewBuilder::new_with_web_context(web_context)
        .with_bounds(bounds)
        .with_background_color((24, 24, 37, 255))
        .with_initialization_script(format!("window.__twitchMultiChatState = {state};"))
        .with_html(include_str!("../assets/multistream-chat.html"))
        .with_ipc_handler(move |request| {
            let Ok(message) = serde_json::from_str::<MultiStreamMessage>(request.body()) else {
                return;
            };
            match message {
                MultiStreamMessage::SelectMultiStreamChat { channel }
                    if is_valid_channel_name(&channel) =>
                {
                    send_multi_stream_event(
                        &proxy,
                        AppEvent::SelectMultiStreamChat { channel },
                        "Could not switch chats",
                    );
                }
                MultiStreamMessage::ExitMultiStream => {
                    send_multi_stream_event(
                        &proxy,
                        AppEvent::ExitMultiStream,
                        "Could not return to Twitch",
                    );
                }
                MultiStreamMessage::SetMultiStreamLayout { layout } => {
                    send_multi_stream_event(
                        &proxy,
                        AppEvent::SetMultiStreamLayout(layout),
                        "Could not change the stream layout",
                    );
                }
                MultiStreamMessage::ReorderMultiStreamChannels { channels }
                    if are_valid_reordered_channel_names(&channels) =>
                {
                    send_multi_stream_event(
                        &proxy,
                        AppEvent::ReorderMultiStreamChannels(channels),
                        "Could not rearrange streams",
                    );
                }
                _ => {}
            }
        });
    Ok(builder.build_as_child(window)?)
}

#[cfg(target_os = "windows")]
fn add_multi_stream_channel(
    window: &tao::window::Window,
    web_context: &mut wry::WebContext,
    plugins: &[Plugin],
    settings: &Settings,
    proxy: tao::event_loop::EventLoopProxy<AppEvent>,
    view: &mut MultiStreamView,
    channel: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let size = window.inner_size();
    let layout = multi_stream_layout(size.width, size.height, window.scale_factor());
    let mut channels = view.channels();
    channels.push(channel.to_owned());
    let index = view.streams.len();
    if !supports_multi_stream_layout(view.layout, channels.len()) {
        view.layout = MultiStreamLayoutMode::Grid;
    }

    let stream = {
        let context = StreamWebViewContext {
            window,
            plugins,
            settings,
            proxy,
        };
        create_stream_webview(
            &context,
            web_context,
            &channels,
            channel,
            stream_bounds(index, channels.len(), layout.grid, layout.gap, view.layout),
            view.active_audio.as_deref(),
            true,
        )?
    };
    let chat = create_chat_webview(window, web_context, channel, rect(layout.chat))?;
    chat.set_visible(false)?;

    view.streams.push(StreamView {
        channel: channel.to_owned(),
        webview: stream,
    });
    view.chats.push(ChatView {
        channel: channel.to_owned(),
        webview: chat,
    });
    Ok(())
}

#[cfg(target_os = "windows")]
fn multi_stream_layout(width: u32, height: u32, scale_factor: f64) -> MultiStreamLayout {
    let scale = scale_factor.max(1.0);
    let min_panel = (280.0 * scale).round() as u32;
    let max_panel = (420.0 * scale).round() as u32;
    let preferred = (width as f64 * 0.32).round() as u32;
    let panel_width = preferred
        .clamp(min_panel, max_panel)
        .min(width / 2)
        .max(1)
        .min(width);
    let panel_x = width.saturating_sub(panel_width);
    let tab_height = ((88.0 * scale).round() as u32).min(height);
    let gap = (2.0 * scale).round().max(1.0) as u32;

    MultiStreamLayout {
        grid: Area {
            x: 0,
            y: 0,
            width: panel_x.saturating_sub(gap),
            height,
        },
        chat_tabs: Area {
            x: panel_x,
            y: 0,
            width: panel_width,
            height: tab_height,
        },
        chat: Area {
            x: panel_x,
            y: tab_height,
            width: panel_width,
            height: height.saturating_sub(tab_height),
        },
        gap,
    }
}

#[cfg(target_os = "windows")]
fn stream_bounds(
    index: usize,
    count: usize,
    grid: Area,
    gap: u32,
    layout: MultiStreamLayoutMode,
) -> wry::Rect {
    use wry::{
        dpi::{PhysicalPosition, PhysicalSize},
        Rect,
    };

    let area = stream_area(index, count, grid, gap, layout);
    Rect {
        position: PhysicalPosition::new(area.x as i32, area.y as i32).into(),
        size: PhysicalSize::new(area.width, area.height).into(),
    }
}

#[cfg(target_os = "windows")]
fn stream_area(
    index: usize,
    count: usize,
    grid: Area,
    gap: u32,
    layout: MultiStreamLayoutMode,
) -> Area {
    if count == 0 {
        return Area {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
    }

    let columns = match layout {
        MultiStreamLayoutMode::Grid => {
            if count == 1 {
                1
            } else {
                2
            }
        }
        MultiStreamLayoutMode::Horizontal => count,
        MultiStreamLayoutMode::Vertical => 1,
    };
    let rows = count.div_ceil(columns);
    let cell_width = grid
        .width
        .saturating_sub(gap.saturating_mul(columns as u32 - 1))
        / columns as u32;
    let cell_height = grid
        .height
        .saturating_sub(gap.saturating_mul(rows as u32 - 1))
        / rows as u32;
    let column = index % columns;
    let row = index / columns;

    let (x, y, width, height) = if layout == MultiStreamLayoutMode::Grid && count == 3 && index == 2
    {
        (
            grid.x,
            grid.y + (row as u32).saturating_mul(cell_height + gap),
            grid.width,
            cell_height,
        )
    } else {
        (
            grid.x + (column as u32).saturating_mul(cell_width + gap),
            grid.y + (row as u32).saturating_mul(cell_height + gap),
            cell_width,
            cell_height,
        )
    };

    Area {
        x,
        y,
        width,
        height,
    }
}

#[cfg(target_os = "windows")]
fn rect(area: Area) -> wry::Rect {
    use wry::{
        dpi::{PhysicalPosition, PhysicalSize},
        Rect,
    };

    Rect {
        position: PhysicalPosition::new(area.x as i32, area.y as i32).into(),
        size: PhysicalSize::new(area.width, area.height).into(),
    }
}

#[cfg(target_os = "windows")]
fn layout_player_webviews(
    window: &tao::window::Window,
    view: &MultiStreamView,
    size: tao::dpi::PhysicalSize<u32>,
) -> wry::Result<()> {
    let layout = multi_stream_layout(size.width, size.height, window.scale_factor());
    let count = view.streams.len();
    for (index, stream) in view.streams.iter().enumerate() {
        stream.webview.set_bounds(stream_bounds(
            index,
            count,
            layout.grid,
            layout.gap,
            view.layout,
        ))?;
    }
    view.chat_tabs.set_bounds(rect(layout.chat_tabs))?;
    for chat in &view.chats {
        chat.webview.set_bounds(rect(layout.chat))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn update_multistream_player_config(view: &MultiStreamView) -> wry::Result<()> {
    let channels = serde_json::to_string(&view.channels()).unwrap_or_else(|_| "[]".into());
    let active_audio = serde_json::to_string(&view.active_audio).unwrap_or_else(|_| "null".into());
    let script = format!(
        "if (window.__twitchMultiStream) {{\
            if (typeof window.__twitchMultiStream.setChannels === 'function') window.__twitchMultiStream.setChannels({channels});\
            if (typeof window.__twitchMultiStream.setAudioChannel === 'function') window.__twitchMultiStream.setAudioChannel({active_audio});\
        }}"
    );
    for stream in &view.streams {
        stream.webview.evaluate_script(&script)?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn update_multistream_chat_tabs(view: &MultiStreamView) -> wry::Result<()> {
    let channels = serde_json::to_string(&view.channels()).unwrap_or_else(|_| "[]".into());
    let active = serde_json::to_string(&view.active_chat).unwrap_or_else(|_| "\"\"".into());
    let layout = serde_json::to_string(&view.layout).unwrap_or_else(|_| "\"grid\"".into());
    view.chat_tabs.evaluate_script(&format!(
        "window.__twitchMultiChat && typeof window.__twitchMultiChat.setChannels === 'function' && window.__twitchMultiChat.setChannels({channels}, {active}, {layout});"
    ))
}

#[cfg(target_os = "windows")]
fn apply_chat_visibility(view: &MultiStreamView) -> wry::Result<()> {
    for chat in &view.chats {
        chat.webview
            .set_visible(chat.channel.eq_ignore_ascii_case(&view.active_chat))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn focus_active_chat(view: &MultiStreamView) -> wry::Result<()> {
    if let Some(chat) = view
        .chats
        .iter()
        .find(|chat| chat.channel.eq_ignore_ascii_case(&view.active_chat))
    {
        chat.webview.focus()?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn refresh_multi_stream_view(
    window: &tao::window::Window,
    view: &MultiStreamView,
) -> wry::Result<()> {
    layout_player_webviews(window, view, window.inner_size())?;
    sync_multi_stream_audio(view)?;
    update_multistream_chat_tabs(view)?;
    apply_chat_visibility(view)?;
    focus_active_chat(view)?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn sync_multi_stream_audio(view: &MultiStreamView) -> wry::Result<()> {
    apply_multi_stream_audio(view)?;
    update_multistream_player_config(view)
}

#[cfg(target_os = "windows")]
fn apply_multi_stream_audio(view: &MultiStreamView) -> wry::Result<()> {
    for stream in &view.streams {
        let audible = view
            .active_audio
            .as_ref()
            .is_some_and(|active| active.eq_ignore_ascii_case(&stream.channel));
        stream.webview.evaluate_script(&format!(
            "window.__twitchMultiStreamSetMuted?.({});",
            !audible
        ))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn next_multi_stream_audio_focus(
    current: Option<&str>,
    channel: &str,
    audible: bool,
    user_action: bool,
) -> Option<String> {
    if audible {
        Some(channel.to_owned())
    } else if user_action && current.is_some_and(|active| active.eq_ignore_ascii_case(channel)) {
        None
    } else {
        current.map(str::to_owned)
    }
}

#[cfg(target_os = "windows")]
fn close_multi_stream_channel(view: &mut MultiStreamView, channel: &str) {
    view.streams
        .retain(|stream| !stream.channel.eq_ignore_ascii_case(channel));
    view.chats
        .retain(|chat| !chat.channel.eq_ignore_ascii_case(channel));

    let remaining_channels = view.channels();
    view.active_chat =
        select_remaining_channel(Some(&view.active_chat), &remaining_channels).unwrap_or_default();
    if view.active_audio.is_some() {
        view.active_audio =
            select_remaining_channel(view.active_audio.as_deref(), &remaining_channels);
    }
    if !supports_multi_stream_layout(view.layout, view.streams.len()) {
        view.layout = MultiStreamLayoutMode::Grid;
    }
}

#[cfg(target_os = "windows")]
fn select_remaining_channel(current: Option<&str>, remaining: &[String]) -> Option<String> {
    current
        .and_then(|current| {
            remaining
                .iter()
                .find(|channel| channel.eq_ignore_ascii_case(current))
                .cloned()
        })
        .or_else(|| remaining.first().cloned())
}

#[cfg(target_os = "windows")]
fn supports_multi_stream_layout(layout: MultiStreamLayoutMode, channel_count: usize) -> bool {
    match layout {
        MultiStreamLayoutMode::Grid => (1..=MAX_MULTI_STREAM_CHANNELS).contains(&channel_count),
        MultiStreamLayoutMode::Horizontal | MultiStreamLayoutMode::Vertical => {
            (1..=2).contains(&channel_count)
        }
    }
}

#[cfg(target_os = "windows")]
fn are_valid_reordered_channel_names(channels: &[String]) -> bool {
    !channels.is_empty()
        && channels.len() <= MAX_MULTI_STREAM_CHANNELS
        && channels
            .iter()
            .all(|channel| is_valid_channel_name(channel))
        && channels
            .iter()
            .map(|channel| channel.to_ascii_lowercase())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == channels.len()
}

#[cfg(target_os = "windows")]
fn is_valid_multi_stream_reordering(current: &[String], requested: &[String]) -> bool {
    if current.len() != requested.len() || !are_valid_reordered_channel_names(requested) {
        return false;
    }
    let current_channels = current
        .iter()
        .map(|channel| channel.to_ascii_lowercase())
        .collect::<std::collections::BTreeSet<_>>();
    let requested_channels = requested
        .iter()
        .map(|channel| channel.to_ascii_lowercase())
        .collect::<std::collections::BTreeSet<_>>();
    current_channels.len() == current.len() && requested_channels == current_channels
}

#[cfg(target_os = "windows")]
fn apply_ui_message(
    settings: &mut Settings,
    message: UiMessage,
    valid_plugins: &std::collections::BTreeSet<String>,
    valid_themes: &std::collections::BTreeSet<String>,
) -> bool {
    match message {
        UiMessage::SetPlugin { name, enabled } if valid_plugins.contains(&name) => {
            if enabled {
                settings.plugins.insert(name);
            } else {
                settings.plugins.remove(&name);
            }
            true
        }
        UiMessage::SetTheme { name }
            if name
                .as_ref()
                .is_none_or(|theme| valid_themes.contains(theme)) =>
        {
            settings.theme = name;
            true
        }
        UiMessage::SetResourceLimits {
            cpu_percent,
            ram_mb,
        } => {
            if cpu_percent.is_some_and(|value| !(10..=100).contains(&value))
                || ram_mb.is_some_and(|value| !(256..=16384).contains(&value))
            {
                return false;
            }
            if let Err(error) = apply_resource_limits(cpu_percent, ram_mb) {
                show_error(&format!("Could not apply resource limits: {error}"));
                return false;
            }
            settings.resource_cpu_percent = cpu_percent;
            settings.resource_ram_mb = ram_mb;
            true
        }
        _ => false,
    }
}

#[cfg(target_os = "windows")]
fn is_valid_channel_name(channel: &str) -> bool {
    !channel.is_empty()
        && channel.len() <= 25
        && channel
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[cfg(target_os = "windows")]
fn are_valid_multi_stream_channels(channels: &[String]) -> bool {
    use std::collections::BTreeSet;

    (MIN_MULTI_STREAM_CHANNELS..=MAX_MULTI_STREAM_CHANNELS).contains(&channels.len())
        && channels
            .iter()
            .all(|channel| is_valid_channel_name(channel))
        && channels
            .iter()
            .map(|channel| channel.to_ascii_lowercase())
            .collect::<BTreeSet<_>>()
            .len()
            == channels.len()
}

#[cfg(target_os = "windows")]
fn can_add_multi_stream_channel(channels: &[String], channel: &str) -> bool {
    is_valid_channel_name(channel)
        && channels.len() < MAX_MULTI_STREAM_CHANNELS
        && !channels
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(channel))
}

#[cfg(target_os = "windows")]
fn apply_resource_limits(
    cpu_percent: Option<u32>,
    ram_mb: Option<u32>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::{Mutex, OnceLock};
    use windows::{
        core::PCWSTR,
        Win32::Foundation::{CloseHandle, HANDLE},
        Win32::System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JobObjectCpuRateControlInformation,
                JobObjectExtendedLimitInformation, SetInformationJobObject,
                JOBOBJECT_CPU_RATE_CONTROL_INFORMATION, JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_0,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_CPU_RATE_CONTROL_ENABLE,
                JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
            },
            Threading::GetCurrentProcess,
        },
    };

    if cpu_percent.is_some_and(|value| !(10..=100).contains(&value))
        || ram_mb.is_some_and(|value| !(256..=16384).contains(&value))
    {
        return Err("Resource limits are outside the supported range".into());
    }

    static JOB_HANDLE: OnceLock<Mutex<Option<isize>>> = OnceLock::new();
    let job_handle = JOB_HANDLE.get_or_init(|| Mutex::new(None));
    let mut job_handle = job_handle
        .lock()
        .map_err(|_| "Resource limit job lock is poisoned")?;
    if cpu_percent.is_none() && ram_mb.is_none() && job_handle.is_none() {
        return Ok(());
    }

    let handle = if let Some(handle) = *job_handle {
        HANDLE(handle as *mut core::ffi::c_void)
    } else {
        let handle = unsafe { CreateJobObjectW(None, PCWSTR::null())? };
        if let Err(error) = unsafe { AssignProcessToJobObject(handle, GetCurrentProcess()) } {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err(error.into());
        }
        *job_handle = Some(handle.0 as isize);
        handle
    };

    if let Some(cpu) = cpu_percent {
        let mut cpu_info = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION::default();
        cpu_info.ControlFlags =
            JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP;
        cpu_info.Anonymous = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_0 { CpuRate: cpu * 100 };
        unsafe {
            SetInformationJobObject(
                handle,
                JobObjectCpuRateControlInformation,
                &cpu_info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_CPU_RATE_CONTROL_INFORMATION>() as u32,
            )?;
        }
    } else {
        let cpu_info = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION::default();
        unsafe {
            SetInformationJobObject(
                handle,
                JobObjectCpuRateControlInformation,
                &cpu_info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_CPU_RATE_CONTROL_INFORMATION>() as u32,
            )?;
        }
    }

    if let Some(ram) = ram_mb {
        let ram = ram.clamp(256, 16384) as usize * 1024 * 1024;
        let mut memory_info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        memory_info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        memory_info.ProcessMemoryLimit = ram;
        unsafe {
            SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &memory_info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )?;
        }
    } else {
        let mut memory_info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        memory_info.BasicLimitInformation.LimitFlags = Default::default();
        memory_info.ProcessMemoryLimit = 0;
        unsafe {
            SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &memory_info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )?;
        }
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn ensure_example(
    directory: &std::path::Path,
    filename: &str,
    source: &str,
) -> std::io::Result<()> {
    use std::{fs, io};

    fs::create_dir_all(directory)?;
    let path = directory.join(filename);
    if path.exists() {
        return Ok(());
    }
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => {
            use std::io::Write;
            file.write_all(source.as_bytes())
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(target_os = "windows")]
fn update_bundled_example(
    directory: &std::path::Path,
    filename: &str,
    source: &str,
    previous_fingerprints: &[u64],
) -> std::io::Result<()> {
    use std::{fs, io};

    fs::create_dir_all(directory)?;
    let path = directory.join(filename);
    match fs::read(&path) {
        Ok(contents) if previous_fingerprints.contains(&normalized_fingerprint(&contents)) => {
            fs::write(path, source)
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            ensure_example(directory, filename, source)
        }
        Err(error) => Err(error),
    }
}

#[cfg(target_os = "windows")]
fn normalized_fingerprint(contents: &[u8]) -> u64 {
    let mut fingerprint = 0xcbf2_9ce4_8422_2325;
    let mut index = 0;
    while index < contents.len() {
        let byte = contents[index];
        if byte == b'\r' && contents.get(index + 1) == Some(&b'\n') {
            index += 1;
            continue;
        }
        fingerprint = (fingerprint ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        index += 1;
    }
    fingerprint
}

#[cfg(target_os = "windows")]
fn load_plugins(plugin_dir: &std::path::Path) -> std::io::Result<Vec<Plugin>> {
    use std::{ffi::OsStr, fs, io};

    let mut plugins = Vec::new();
    for entry in fs::read_dir(plugin_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file()
            || !entry
                .path()
                .extension()
                .and_then(OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("js"))
        {
            continue;
        }
        let path = entry.path();
        let filename = entry.file_name().to_string_lossy().into_owned();
        let source = fs::read_to_string(&path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("Could not read plugin {}: {error}", path.display()),
            )
        })?;
        plugins.push(Plugin { filename, source });
    }
    plugins.sort_by(|left, right| left.filename.cmp(&right.filename));
    Ok(plugins)
}

#[cfg(target_os = "windows")]
fn load_themes(theme_dir: &std::path::Path) -> std::io::Result<Vec<Theme>> {
    use std::{ffi::OsStr, fs, io};

    let mut themes = Vec::new();
    for entry in fs::read_dir(theme_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file()
            || !entry
                .path()
                .extension()
                .and_then(OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("css"))
        {
            continue;
        }
        let path = entry.path();
        let source = fs::read_to_string(&path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("Could not read theme {}: {error}", path.display()),
            )
        })?;
        themes.push(Theme {
            filename: entry.file_name().to_string_lossy().into_owned(),
            source,
        });
    }
    themes.sort_by(|left, right| left.filename.cmp(&right.filename));
    Ok(themes)
}

#[cfg(target_os = "windows")]
fn load_settings(path: &std::path::Path) -> std::io::Result<Settings> {
    use std::{fs, io};

    match fs::read(path) {
        Ok(contents) => serde_json::from_slice(&contents)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(error) => Err(error),
    }
}

#[cfg(target_os = "windows")]
fn save_settings(path: &std::path::Path, settings: &Settings) -> std::io::Result<()> {
    let contents = serde_json::to_vec_pretty(settings)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    std::fs::write(path, contents)
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::{
        apply_ui_message, ensure_example, load_plugins, load_themes, Settings, UiMessage,
        BUNDLED_PLUGINS, BUNDLED_THEMES,
    };
    use std::collections::BTreeSet;

    #[test]
    fn plugins_are_disabled_by_default() {
        assert!(Settings::default().plugins.is_empty());
    }

    #[test]
    fn only_discovered_plugins_can_be_enabled() {
        let valid_plugins = BTreeSet::from(["example.js".to_owned()]);
        let valid_themes = BTreeSet::new();
        let mut settings = Settings::default();

        assert!(!apply_ui_message(
            &mut settings,
            UiMessage::SetPlugin {
                name: "unknown.js".to_owned(),
                enabled: true,
            },
            &valid_plugins,
            &valid_themes,
        ));
        assert!(settings.plugins.is_empty());

        assert!(apply_ui_message(
            &mut settings,
            UiMessage::SetPlugin {
                name: "example.js".to_owned(),
                enabled: true,
            },
            &valid_plugins,
            &valid_themes,
        ));
        assert_eq!(settings.plugins, valid_plugins);
    }

    #[test]
    fn only_discovered_themes_can_be_selected() {
        let valid_plugins = BTreeSet::new();
        let valid_themes = BTreeSet::from(["theme.css".to_owned()]);
        let mut settings = Settings::default();

        assert!(!apply_ui_message(
            &mut settings,
            UiMessage::SetTheme {
                name: Some("unknown.css".to_owned()),
            },
            &valid_plugins,
            &valid_themes,
        ));
        assert!(settings.theme.is_none());

        assert!(apply_ui_message(
            &mut settings,
            UiMessage::SetTheme {
                name: Some("theme.css".to_owned()),
            },
            &valid_plugins,
            &valid_themes,
        ));
        assert_eq!(settings.theme.as_deref(), Some("theme.css"));
    }

    #[test]
    fn resource_limits_reject_out_of_range_values() {
        let valid_plugins = BTreeSet::new();
        let valid_themes = BTreeSet::new();
        let mut settings = Settings::default();

        assert!(!apply_ui_message(
            &mut settings,
            UiMessage::SetResourceLimits {
                cpu_percent: Some(5),
                ram_mb: None,
            },
            &valid_plugins,
            &valid_themes,
        ));
        assert!(!apply_ui_message(
            &mut settings,
            UiMessage::SetResourceLimits {
                cpu_percent: None,
                ram_mb: Some(128),
            },
            &valid_plugins,
            &valid_themes,
        ));
    }

    #[test]
    fn no_resource_limits_do_not_create_a_windows_job() {
        super::apply_resource_limits(None, None).unwrap();
    }

    #[test]
    fn bundled_plugins_are_installed_and_discovered_automatically() {
        let directory = std::env::temp_dir().join(format!(
            "twitch-client-bundled-plugins-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        for (filename, source) in BUNDLED_PLUGINS {
            ensure_example(&directory, filename, source).unwrap();
        }
        let plugins = load_plugins(&directory).unwrap();
        assert!(plugins
            .iter()
            .any(|plugin| plugin.filename == "ad-blocker.js"));
        assert!(plugins
            .iter()
            .any(|plugin| plugin.filename == "chat-avatars.js"));
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn bundled_themes_are_installed_and_discovered_automatically() {
        let directory = std::env::temp_dir().join(format!(
            "twitch-client-bundled-themes-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        for (filename, source) in BUNDLED_THEMES {
            ensure_example(&directory, filename, source).unwrap();
        }
        let themes = load_themes(&directory).unwrap();
        assert!(themes
            .iter()
            .any(|theme| theme.filename == "simpleblue.css"));
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn bundled_plugin_updates_preserve_user_customizations() {
        let directory = std::env::temp_dir().join(format!(
            "twitch-client-bundled-plugin-update-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let previous = b"bundled plugin\r\nversion one";
        let expected = super::normalized_fingerprint(b"bundled plugin\nversion one");
        std::fs::write(directory.join("ad-blocker.js"), previous).unwrap();

        super::update_bundled_example(&directory, "ad-blocker.js", "updated plugin", &[expected])
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(directory.join("ad-blocker.js")).unwrap(),
            "updated plugin"
        );

        std::fs::write(directory.join("ad-blocker.js"), "user customization").unwrap();
        super::update_bundled_example(&directory, "ad-blocker.js", "new default", &[expected])
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(directory.join("ad-blocker.js")).unwrap(),
            "user customization"
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn multi_stream_requires_unique_valid_channel_names() {
        assert!(super::are_valid_multi_stream_channels(&[
            "first".to_owned(),
            "second_2".to_owned(),
        ]));
        assert!(!super::are_valid_multi_stream_channels(
            &["only".to_owned()]
        ));
        assert!(!super::are_valid_multi_stream_channels(&[
            "same".to_owned(),
            "SAME".to_owned(),
        ]));
        assert!(!super::are_valid_multi_stream_channels(&[
            "valid".to_owned(),
            "invalid/name".to_owned(),
        ]));
        assert!(!super::are_valid_multi_stream_channels(&[
            "one".to_owned(),
            "two".to_owned(),
            "three".to_owned(),
            "four".to_owned(),
            "five".to_owned(),
        ]));
    }

    #[test]
    fn multi_stream_channel_additions_are_limited_and_unique() {
        let channels = vec!["first".to_owned(), "second".to_owned()];
        assert!(super::can_add_multi_stream_channel(&channels, "third"));
        assert!(!super::can_add_multi_stream_channel(&channels, "FIRST"));
        assert!(!super::can_add_multi_stream_channel(
            &channels,
            "invalid/name"
        ));

        let full = vec![
            "one".to_owned(),
            "two".to_owned(),
            "three".to_owned(),
            "four".to_owned(),
        ];
        assert!(!super::can_add_multi_stream_channel(&full, "five"));
    }

    #[test]
    fn multi_stream_layouts_limit_linear_modes_to_two_streams() {
        use super::MultiStreamLayoutMode::{Grid, Horizontal, Vertical};

        assert!(super::supports_multi_stream_layout(Grid, 4));
        assert!(super::supports_multi_stream_layout(Horizontal, 2));
        assert!(super::supports_multi_stream_layout(Vertical, 2));
        assert!(!super::supports_multi_stream_layout(Horizontal, 3));
        assert!(!super::supports_multi_stream_layout(Vertical, 3));
        assert!(!super::supports_multi_stream_layout(Grid, 0));
    }

    #[test]
    fn multi_stream_layout_modes_place_players_in_distinct_slots() {
        use super::{
            Area,
            MultiStreamLayoutMode::{Grid, Horizontal, Vertical},
        };

        let bounds = Area {
            x: 0,
            y: 0,
            width: 1000,
            height: 800,
        };
        let left = super::stream_area(0, 2, bounds, 10, Horizontal);
        let right = super::stream_area(1, 2, bounds, 10, Horizontal);
        assert_eq!((left.x, left.y), (0, 0));
        assert_eq!((right.x, right.y), (505, 0));
        assert_eq!(left.width, right.width);

        let top = super::stream_area(0, 2, bounds, 10, Vertical);
        let bottom = super::stream_area(1, 2, bounds, 10, Vertical);
        assert_eq!((top.x, top.y), (0, 0));
        assert_eq!((bottom.x, bottom.y), (0, 405));
        assert_eq!(top.height, bottom.height);

        let grid_bottom = super::stream_area(2, 3, bounds, 10, Grid);
        assert_eq!(grid_bottom.width, bounds.width);
        assert_eq!(grid_bottom.y, 405);
    }

    #[test]
    fn stream_reordering_requires_an_exact_unique_channel_permutation() {
        let current = vec!["first".to_owned(), "second".to_owned()];
        assert!(super::is_valid_multi_stream_reordering(
            &current,
            &["SECOND".to_owned(), "first".to_owned()],
        ));
        assert!(!super::is_valid_multi_stream_reordering(
            &current,
            &["first".to_owned(), "first".to_owned()],
        ));
        assert!(!super::is_valid_multi_stream_reordering(
            &current,
            &["first".to_owned()],
        ));
        assert!(!super::is_valid_multi_stream_reordering(
            &current,
            &["first".to_owned(), "unknown".to_owned()],
        ));
    }

    #[test]
    fn closing_a_stream_preserves_or_replaces_the_active_selection() {
        let remaining = vec!["first".to_owned(), "third".to_owned()];
        assert_eq!(
            super::select_remaining_channel(Some("THIRD"), &remaining),
            Some("third".to_owned())
        );
        assert_eq!(
            super::select_remaining_channel(Some("second"), &remaining),
            Some("first".to_owned())
        );
        assert_eq!(super::select_remaining_channel(Some("second"), &[]), None);
    }

    #[test]
    fn passive_video_mutes_do_not_clear_audio_focus() {
        assert_eq!(
            super::next_multi_stream_audio_focus(Some("first"), "first", false, false),
            Some("first".to_owned())
        );
        assert_eq!(
            super::next_multi_stream_audio_focus(Some("first"), "second", true, false),
            Some("second".to_owned())
        );
        assert_eq!(
            super::next_multi_stream_audio_focus(Some("first"), "first", false, true),
            None
        );
    }

    #[test]
    fn multi_stream_players_use_the_twitch_embed_url_and_mute_setting() {
        assert_eq!(
            super::multi_stream_player_url("first_channel", false),
            "https://player.twitch.tv/?channel=first_channel&parent=www.twitch.tv&autoplay=true&muted=false"
        );
        assert_eq!(
            super::multi_stream_player_url("second_channel", true),
            "https://player.twitch.tv/?channel=second_channel&parent=www.twitch.tv&autoplay=true&muted=true"
        );
    }

    #[test]
    fn multi_stream_layout_reserves_space_for_the_chat_panel() {
        let layout = super::multi_stream_layout(1280, 800, 1.0);
        assert!(layout.grid.width > 0);
        assert!(layout.chat.width > 0);
        assert!(layout.grid.width <= layout.chat.x);
        assert_eq!(layout.chat.x, layout.chat_tabs.x);
        assert_eq!(layout.chat.y, layout.chat_tabs.height);
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("This Twitch client currently supports Windows only.");
}
