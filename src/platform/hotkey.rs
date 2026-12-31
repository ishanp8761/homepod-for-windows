use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

pub struct HotkeyHandle {
    _manager: GlobalHotKeyManager,
    hotkey_id: u32,
    description: &'static str,
}

impl HotkeyHandle {
    pub fn register_default() -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
        let candidates = [
            (
                Modifiers::CONTROL | Modifiers::SHIFT,
                Code::KeyH,
                "Ctrl+Shift+H",
            ),
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::KeyH,
                "Ctrl+Alt+H",
            ),
        ];

        for (mods, code, label) in candidates {
            let hk = HotKey::new(Some(mods), code);
            if manager.register(hk).is_ok() {
                return Ok(Self {
                    _manager: manager,
                    hotkey_id: hk.id(),
                    description: label,
                });
            }
        }
        Err("Global hotkey unavailable (already registered by another application).".into())
    }

    pub fn description(&self) -> &str {
        self.description
    }

    pub fn poll_triggered(&self) -> bool {
        let mut triggered = false;
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.id == self.hotkey_id && ev.state == HotKeyState::Pressed {
                triggered = true;
            }
        }
        triggered
    }
}
