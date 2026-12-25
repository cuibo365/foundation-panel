use log::debug;
use tauri::{AppHandle, Runtime, image::Image};

use super::{CURRENT_CORE_ICON, TRAY_ID};

/// 唯一托盘图标（easy-remote-client 同款，512×512 PNG 编译进二进制）。
/// 四态（default/playing/pausing/locked/disconnected）不再切图标，全部显示这一张。
const TRAY_ICON_BYTES: &[u8] = include_bytes!("../../icons/tray/icon.png");

pub(super) fn load_initial_tray_icon<R: Runtime>(app: &AppHandle<R>) -> Image<'_> {
    load_tray_icon().unwrap_or_else(|e| {
        debug!(
            "Failed to load bundled tray icon, using app icon: {}",
            e
        );
        app.default_window_icon().unwrap().clone()
    })
}

pub(super) fn apply_tray_icon<R: Runtime>(app: &AppHandle<R>, icon: &str) {
    // 图标恒定：状态名只记账，不再换图（保留 CURRENT_CORE_ICON 语义防重复 set）。
    {
        let current_icon = CURRENT_CORE_ICON.lock().unwrap();
        if current_icon.as_deref() == Some(icon) {
            return;
        }
    }

    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };

    match load_tray_icon() {
        Ok(image) => {
            if let Err(e) = tray.set_icon(Some(image)) {
                debug!("Failed to apply tray icon: {}", e);
                return;
            }
            *CURRENT_CORE_ICON.lock().unwrap() = Some(icon.to_string());
        }
        Err(e) => debug!("Failed to load tray icon: {}", e),
    }
}

pub(super) fn apply_disconnected_tray_icon<R: Runtime>(app: &AppHandle<R>) {
    const ICON_STATE: &str = "disconnected";
    {
        let current_icon = CURRENT_CORE_ICON.lock().unwrap();
        if current_icon.as_deref() == Some(ICON_STATE) {
            return;
        }
    }

    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    match load_tray_icon() {
        Ok(image) => {
            if let Err(e) = tray.set_icon(Some(image)) {
                debug!("Failed to apply disconnected tray icon: {}", e);
                return;
            }
            *CURRENT_CORE_ICON.lock().unwrap() = Some(ICON_STATE.to_string());
        }
        Err(e) => debug!("Failed to load disconnected tray icon: {}", e),
    }
}

fn load_tray_icon() -> Result<Image<'static>, String> {
    let image = image::ImageReader::new(std::io::Cursor::new(TRAY_ICON_BYTES))
        .with_guessed_format()
        .map_err(|error| error.to_string())?
        .decode()
        .map_err(|error| error.to_string())?
        .to_rgba8();
    let (width, height) = image.dimensions();
    Ok(Image::new_owned(image.into_raw(), width, height))
}
