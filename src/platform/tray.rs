use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Open,
    ToggleConnect,
    ToggleMute,
    Exit,
}

pub struct SystemTray {
    _tray: TrayIcon,
    id_open: MenuId,
    id_connect: MenuId,
    id_mute: MenuId,
    id_exit: MenuId,
}

impl SystemTray {
    pub fn init(icon_rgba: Vec<u8>, width: u32, height: u32) -> Result<Self, String> {
        let menu = Menu::new();
        let item_open = MenuItem::new("Open HomePod for Windows", true, None);
        let item_connect = MenuItem::new("Connect / Disconnect", true, None);
        let item_mute = MenuItem::new("Mute / Unmute", true, None);
        let item_exit = MenuItem::new("Exit", true, None);

        let id_open = item_open.id().clone();
        let id_connect = item_connect.id().clone();
        let id_mute = item_mute.id().clone();
        let id_exit = item_exit.id().clone();

        menu.append(&item_open).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_connect).map_err(|e| e.to_string())?;
        menu.append(&item_mute).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_exit).map_err(|e| e.to_string())?;

        let icon = Icon::from_rgba(icon_rgba, width, height).map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("HomePod for Windows")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            _tray: tray,
            id_open,
            id_connect,
            id_mute,
            id_exit,
        })
    }

    pub fn poll_action(&self) -> Option<TrayAction> {
        let ev = MenuEvent::receiver().try_recv().ok()?;
        if ev.id == self.id_open {
            Some(TrayAction::Open)
        } else if ev.id == self.id_connect {
            Some(TrayAction::ToggleConnect)
        } else if ev.id == self.id_mute {
            Some(TrayAction::ToggleMute)
        } else if ev.id == self.id_exit {
            Some(TrayAction::Exit)
        } else {
            None
        }
    }
}
