//! Kontrol media Windows (SMTC) lewat `Windows.Media.Control` (D13).
//! Semua operasi WinRT dijalankan di thread pekerja MTA agar tidak memblokir UI Slint.

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    CurrentSessionChangedEventArgs, GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus, MediaPropertiesChangedEventArgs,
    PlaybackInfoChangedEventArgs,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaState {
    pub active: bool,
    pub playing: bool,
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone, Copy)]
enum Cmd {
    Refresh,
    PlayPause,
    Next,
    Previous,
    Stop,
}

static CMD_TX: Mutex<Option<Sender<Cmd>>> = Mutex::new(None);
static LAST_STATE: OnceLock<Mutex<MediaState>> = OnceLock::new();

fn last_state() -> &'static Mutex<MediaState> {
    LAST_STATE.get_or_init(|| Mutex::new(MediaState::default()))
}

fn send_cmd(cmd: Cmd) {
    if let Ok(guard) = CMD_TX.lock()
        && let Some(tx) = guard.as_ref()
    {
        let _ = tx.send(cmd);
    }
}

pub fn play_pause() {
    send_cmd(Cmd::PlayPause);
}

pub fn next() {
    send_cmd(Cmd::Next);
}

pub fn previous() {
    send_cmd(Cmd::Previous);
}

pub fn stop() {
    send_cmd(Cmd::Stop);
    if let Ok(mut guard) = CMD_TX.lock() {
        *guard = None;
    }
}

fn read_session(session: &GlobalSystemMediaTransportControlsSession) -> MediaState {
    let status = session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .unwrap_or(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Closed);

    if matches!(
        status,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus::Closed
            | GlobalSystemMediaTransportControlsSessionPlaybackStatus::Stopped
    ) {
        return MediaState::default();
    }

    let playing = status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let Ok(op) = session.TryGetMediaPropertiesAsync() else {
        return MediaState::default();
    };
    let Ok(props) = op.join() else {
        return MediaState::default();
    };
    let title = props
        .Title()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let artist = props
        .Artist()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    if title.trim().is_empty() {
        return MediaState::default();
    }
    MediaState {
        active: true,
        playing,
        title,
        artist,
    }
}

pub fn start(on_change: impl Fn(MediaState) + Send + 'static) {
    if let Ok(guard) = CMD_TX.lock()
        && guard.is_some()
    {
        return;
    }
    let (tx, rx) = mpsc::channel::<Cmd>();
    if let Ok(mut guard) = CMD_TX.lock() {
        *guard = Some(tx.clone());
    }

    let _ = std::thread::Builder::new()
        .name("mashell-media".into())
        .spawn(move || {
            // SAFETY: thread khusus MTA untuk WinRT SMTC, diakhiri CoUninitialize di bawah.
            let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };

            let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                .ok()
                .and_then(|op| op.join().ok());

            let Some(manager) = manager else {
                crate::log::warn(
                    "SMTC GlobalSystemMediaTransportControlsSessionManager gagal dibuka",
                );
                if com_ok {
                    unsafe { CoUninitialize() };
                }
                return;
            };

            let tx_ev = tx.clone();
            let _mgr_tok = manager.CurrentSessionChanged(&TypedEventHandler::<
                GlobalSystemMediaTransportControlsSessionManager,
                CurrentSessionChangedEventArgs,
            >::new(move |_, _| {
                let _ = tx_ev.send(Cmd::Refresh);
                Ok(())
            }));

            let mut attached_id: Option<String> = None;
            let mut pb_tok = None;
            let mut mp_tok = None;
            let mut attached_session: Option<GlobalSystemMediaTransportControlsSession> = None;

            let emit = |state: MediaState| {
                let changed = if let Ok(mut prev) = last_state().lock() {
                    if *prev == state {
                        false
                    } else {
                        *prev = state.clone();
                        true
                    }
                } else {
                    true
                };
                if changed {
                    on_change(state);
                }
            };

            let mut sync = || {
                let session = manager.GetCurrentSession().ok();
                let new_id = session
                    .as_ref()
                    .and_then(|s| s.SourceAppUserModelId().ok().map(|h| h.to_string_lossy()));
                if new_id != attached_id {
                    if let Some(old) = attached_session.take() {
                        if let Some(tok) = pb_tok.take() {
                            let _ = old.RemovePlaybackInfoChanged(tok);
                        }
                        if let Some(tok) = mp_tok.take() {
                            let _ = old.RemoveMediaPropertiesChanged(tok);
                        }
                    }
                    if let Some(ref s) = session {
                        let tx1 = tx.clone();
                        pb_tok = s
                            .PlaybackInfoChanged(&TypedEventHandler::<
                                GlobalSystemMediaTransportControlsSession,
                                PlaybackInfoChangedEventArgs,
                            >::new(
                                move |_, _| {
                                    let _ = tx1.send(Cmd::Refresh);
                                    Ok(())
                                },
                            ))
                            .ok();
                        let tx2 = tx.clone();
                        mp_tok = s
                            .MediaPropertiesChanged(&TypedEventHandler::<
                                GlobalSystemMediaTransportControlsSession,
                                MediaPropertiesChangedEventArgs,
                            >::new(
                                move |_, _| {
                                    let _ = tx2.send(Cmd::Refresh);
                                    Ok(())
                                },
                            ))
                            .ok();
                        attached_session = Some(s.clone());
                    }
                    attached_id = new_id;
                }
                let state = session.as_ref().map(read_session).unwrap_or_default();
                emit(state);
            };

            sync();
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    Cmd::Stop => break,
                    Cmd::Refresh => sync(),
                    Cmd::PlayPause => {
                        if let Ok(s) = manager.GetCurrentSession()
                            && let Ok(op) = s.TryTogglePlayPauseAsync()
                        {
                            let _ = op.join();
                        }
                        sync();
                    }
                    Cmd::Next => {
                        if let Ok(s) = manager.GetCurrentSession()
                            && let Ok(op) = s.TrySkipNextAsync()
                        {
                            let _ = op.join();
                        }
                        sync();
                    }
                    Cmd::Previous => {
                        if let Ok(s) = manager.GetCurrentSession()
                            && let Ok(op) = s.TrySkipPreviousAsync()
                        {
                            let _ = op.join();
                        }
                        sync();
                    }
                }
            }

            if let Some(old) = attached_session.take() {
                if let Some(tok) = pb_tok.take() {
                    let _ = old.RemovePlaybackInfoChanged(tok);
                }
                if let Some(tok) = mp_tok.take() {
                    let _ = old.RemoveMediaPropertiesChanged(tok);
                }
            }
            if com_ok {
                // SAFETY: pasangan CoInitializeEx di atas pada thread yang sama.
                unsafe { CoUninitialize() };
            }
        });
}
