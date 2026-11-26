//! Per-user native browser bounds, clamped to available monitor work areas on restoration.
use serde::{Deserialize, Serialize};
use tauri::{Manager, WebviewWindowBuilder};
#[derive(Serialize, Deserialize)]
struct Bounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    #[serde(default)]
    frame_width: u32,
    #[serde(default = "default_frame_height")]
    frame_height: u32,
}
fn default_frame_height() -> u32 {
    80
}
fn path(app: &tauri::AppHandle, label: &str) -> Option<std::path::PathBuf> {
    Some(
        super::configuration_dir(app)
            .ok()?
            .join(format!("{label}-window.json")),
    )
}
pub fn save(window: &tauri::Window) {
    if window.is_maximized().unwrap_or(true) || window.is_minimized().unwrap_or(true) {
        return;
    }
    let (Ok(position), Ok(size), Ok(inner), Some(path)) = (
        window.outer_position(),
        window.outer_size(),
        window.inner_size(),
        path(window.app_handle(), window.label()),
    ) else {
        return;
    };
    if size.width == 0 || size.height == 0 {
        return;
    }
    let b = Bounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        frame_width: size.width.saturating_sub(inner.width),
        frame_height: size.height.saturating_sub(inner.height),
    };
    if let (Some(parent), Ok(bytes)) = (path.parent(), serde_json::to_vec(&b))
        && std::fs::create_dir_all(parent).is_ok()
    {
        let _ = std::fs::write(path, bytes);
    }
}
pub fn restore<'a>(
    app: &tauri::AppHandle,
    label: &str,
    builder: WebviewWindowBuilder<'a, tauri::Wry, tauri::AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, tauri::AppHandle> {
    let Some(bounds) = path(app, label)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Bounds>(&b).ok())
    else {
        return builder;
    };
    let Ok(monitors) = app.available_monitors() else {
        return builder;
    };
    let Some(monitor) = monitors
        .iter()
        .find(|m| {
            let p = m.position();
            let s = m.size();
            i64::from(bounds.x) >= i64::from(p.x)
                && i64::from(bounds.x) < i64::from(p.x) + i64::from(s.width)
                && i64::from(bounds.y) >= i64::from(p.y)
                && i64::from(bounds.y) < i64::from(p.y) + i64::from(s.height)
        })
        .or(monitors.first())
    else {
        return builder;
    };
    let area = monitor.work_area();
    let (x, y, w, h) = clamp(
        &bounds,
        area.position.x,
        area.position.y,
        area.size.width,
        area.size.height,
    );
    let scale = monitor.scale_factor();
    let width = f64::from(w.saturating_sub(bounds.frame_width).max(1)) / scale;
    let height = f64::from(h.saturating_sub(bounds.frame_height).max(1)) / scale;
    builder
        .min_inner_size(900.0_f64.min(width), 600.0_f64.min(height))
        .inner_size(width, height)
        .position(f64::from(x) / scale, f64::from(y) / scale)
}
fn clamp(b: &Bounds, x: i32, y: i32, w: u32, h: u32) -> (i32, i32, u32, u32) {
    let w = w.max(1);
    let h = h.max(1);
    let width = b.width.clamp(900.min(w), w.max(1));
    let height = b.height.clamp(600.min(h), h.max(1));
    let left = i64::from(b.x).clamp(i64::from(x), i64::from(x) + i64::from(w - width));
    let top = i64::from(b.y).clamp(i64::from(y), i64::from(y) + i64::from(h - height));
    (
        i32::try_from(left).unwrap_or(x),
        i32::try_from(top).unwrap_or(y),
        width,
        height,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restored_bounds_fit_changed_displays_and_negative_origins() {
        let b = Bounds {
            x: 5000,
            y: -9000,
            width: 4000,
            height: 3000,
            frame_width: 0,
            frame_height: 80,
        };
        assert_eq!(clamp(&b, -1920, 0, 1920, 1080), (-1920, 0, 1920, 1080));
        let b = Bounds {
            x: -2000,
            y: 100,
            width: 1000,
            height: 700,
            frame_width: 0,
            frame_height: 80,
        };
        assert_eq!(clamp(&b, -1920, 0, 1920, 1080), (-1920, 100, 1000, 700));
    }
}
