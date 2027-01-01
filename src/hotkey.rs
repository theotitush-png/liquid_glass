use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};

pub struct Hotkey {
    _manager: GlobalHotKeyManager,
}

impl Hotkey {
    pub fn register_toggle() -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
        let key = HotKey::new(Some(Modifiers::empty()), Code::KeyK);
        manager.register(key).map_err(|e| e.to_string())?;
        Ok(Self { _manager: manager })
    }
}
