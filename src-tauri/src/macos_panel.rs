use log::info;
use tauri::{Manager, WebviewWindow};
use tauri_nspanel::{tauri_panel, CollectionBehavior, PanelLevel, StyleMask, WebviewWindowExt};

// A regular Tauri (NSWindow) window cannot be drawn over another app's native
// macOS fullscreen Space, even with `alwaysOnTop` / `visibleOnAllWorkspaces`
// (tauri-apps/tauri#9556). Converting it to an NSPanel with the right collection
// behavior lets the overlay float above a fullscreen app such as Dofus.
tauri_panel! {
    panel!(OverlayPanel {
        config: {
            can_become_key_window: true,
            can_become_main_window: false,
            is_floating_panel: true,
            hides_on_deactivate: false
        }
    })
}

pub fn convert_to_overlay_panel(window: &WebviewWindow) -> tauri::Result<()> {
    let panel = window.to_panel::<OverlayPanel>()?;

    panel.set_level(PanelLevel::Floating.value());

    // Non-activating so the overlay shows over a fullscreen app without pulling
    // focus; resizable is kept since window decorations are disabled.
    panel.set_style_mask(StyleMask::empty().nonactivating_panel().resizable().into());

    // Let the panel show on the same Space as a fullscreen app and join every Space.
    panel.set_collection_behavior(
        CollectionBehavior::new()
            .full_screen_auxiliary()
            .can_join_all_spaces()
            .into(),
    );

    panel.show();
    panel.order_front_regardless();

    info!("[MacosPanel] Main window converted to overlay panel");
    Ok(())
}
