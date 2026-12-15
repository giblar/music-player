use gtk4::gdk::Display;
use gtk4::{CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};
use libadwaita as adw;

use crate::models::{ThemePreference, UiIntensity};

/// Applies Libadwaita color scheme and loads the dedicated Neobrutalist CSS stylesheet.
pub fn apply_theme_and_css(
    provider: &CssProvider,
    theme: ThemePreference,
    intensity: UiIntensity,
) {
    let style_manager = adw::StyleManager::default();
    match theme {
        ThemePreference::System => style_manager.set_color_scheme(adw::ColorScheme::Default),
        ThemePreference::Light => style_manager.set_color_scheme(adw::ColorScheme::ForceLight),
        ThemePreference::Dark => style_manager.set_color_scheme(adw::ColorScheme::ForceDark),
    }

    let is_dark = style_manager.is_dark();
    let css = build_neobrutalist_css(is_dark, intensity);
    provider.load_from_string(&css);

    if let Some(display) = Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn build_neobrutalist_css(is_dark: bool, intensity: UiIntensity) -> String {
    let (border_px, shadow_px, shadow_active_px) = match intensity {
        UiIntensity::Subtle => (2, 2, 1),
        UiIntensity::Standard => (3, 4, 1),
        UiIntensity::Bold => (4, 6, 2),
    };

    let (
        bg_canvas,
        bg_surface,
        bg_sidebar,
        border_color,
        shadow_color,
        fg_primary,
        fg_muted,
        accent_yellow,
        accent_yellow_fg,
        accent_mint,
        accent_coral,
        accent_blue,
        row_hover,
    ) = if is_dark {
        (
            "#16161A",
            "#23232B",
            "#1C1C23",
            "#F5EFE6",
            "#000000",
            "#FAF6EE",
            "#C2C0CC",
            "#FFD400",
            "#111111",
            "#06D6A0",
            "#FF595E",
            "#4EA8DE",
            "#2E2E38",
        )
    } else {
        (
            "#FAF6EE",
            "#FFFFFF",
            "#EFE8D8",
            "#111111",
            "#111111",
            "#111111",
            "#424242",
            "#FFD400",
            "#111111",
            "#06D6A0",
            "#FF595E",
            "#2B6CB0",
            "#F3ECDC",
        )
    };

    format!(
        r#"
/* === MUSE NEOBRUTALIST THEME === */

window, .muse-window {{
    background-color: {bg_canvas};
    color: {fg_primary};
}}

.muse-headerbar {{
    background-color: {bg_sidebar};
    color: {fg_primary};
    border-bottom: {border_px}px solid {border_color};
    box-shadow: none;
    padding: 4px 8px;
}}

.muse-brand {{
    font-size: 20px;
    font-weight: 900;
    letter-spacing: 2px;
    color: {accent_yellow_fg};
    background-color: {accent_yellow};
    border: {border_px}px solid {border_color};
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 4px 12px;
    border-radius: 0px;
}}

/* Sidebar */
.muse-sidebar {{
    background-color: {bg_sidebar};
    border-right: {border_px}px solid {border_color};
    padding: 12px;
}}

.muse-nav-btn {{
    background-color: {bg_surface};
    background-image: none;
    color: {fg_primary};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 10px 14px;
    font-weight: 800;
    font-size: 14px;
    margin-bottom: 4px;
}}

.muse-nav-btn:hover {{
    background-color: {row_hover};
}}

.muse-nav-btn:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
}}

.muse-nav-btn.muse-nav-active {{
    background-color: {accent_yellow};
    color: {accent_yellow_fg};
}}

/* Cards & Containers */
.muse-card {{
    background-color: {bg_surface};
    color: {fg_primary};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 14px;
}}

.muse-card-accent {{
    background-color: {accent_yellow};
    color: {accent_yellow_fg};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 14px;
}}

.muse-artwork-frame {{
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    background-color: {accent_yellow};
}}

.muse-artwork-placeholder {{
    background-color: {accent_yellow};
    color: {accent_yellow_fg};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-weight: 900;
}}

/* Buttons */
.muse-btn {{
    background-color: {bg_surface};
    background-image: none;
    color: {fg_primary};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-weight: 800;
    padding: 6px 12px;
    min-height: 32px;
}}

.muse-btn:hover {{
    background-color: {row_hover};
}}

.muse-btn:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
}}

.muse-btn-primary {{
    background-color: {accent_yellow};
    background-image: none;
    color: {accent_yellow_fg};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-weight: 900;
    padding: 6px 14px;
    min-height: 34px;
}}

.muse-btn-primary:hover {{
    background-color: {accent_mint};
    color: #111111;
}}

.muse-btn-primary:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
}}

.muse-btn-mint {{
    background-color: {accent_mint};
    background-image: none;
    color: #111111;
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-weight: 800;
    padding: 6px 12px;
}}

.muse-btn-mint:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
}}

.muse-btn-danger {{
    background-color: {accent_coral};
    background-image: none;
    color: #111111;
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-weight: 800;
    padding: 6px 12px;
}}

.muse-btn-danger:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
}}

.muse-btn-toggle-active {{
    background-color: {accent_mint};
    background-image: none;
    color: #111111;
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    font-weight: 900;
}}

/* Inputs */
.muse-entry, entry.muse-entry, searchentry.muse-entry {{
    background-color: {bg_surface};
    color: {fg_primary};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 6px 10px;
    font-weight: 600;
}}

/* Typography */
.muse-page-title {{
    font-size: 26px;
    font-weight: 900;
    letter-spacing: 0.5px;
    color: {fg_primary};
}}

.muse-section-title {{
    font-size: 16px;
    font-weight: 900;
    letter-spacing: 0.5px;
    color: {fg_primary};
}}

.muse-track-title {{
    font-size: 14px;
    font-weight: 800;
    color: {fg_primary};
}}

.muse-muted {{
    font-size: 12px;
    font-weight: 600;
    color: {fg_muted};
}}

.muse-badge {{
    background-color: {accent_blue};
    color: #FFFFFF;
    border: 2px solid {border_color};
    border-radius: 0px;
    padding: 2px 6px;
    font-size: 11px;
    font-weight: 800;
}}

.muse-badge-warn {{
    background-color: {accent_coral};
    color: #111111;
    border: 2px solid {border_color};
    border-radius: 0px;
    padding: 2px 6px;
    font-size: 11px;
    font-weight: 800;
}}

.muse-badge-ok {{
    background-color: {accent_mint};
    color: #111111;
    border: 2px solid {border_color};
    border-radius: 0px;
    padding: 2px 6px;
    font-size: 11px;
    font-weight: 800;
}}

/* Track rows */
.muse-list-box {{
    background-color: transparent;
}}

.muse-track-row {{
    background-color: {bg_surface};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    padding: 8px 12px;
    margin-bottom: 6px;
}}

.muse-track-row:hover {{
    background-color: {row_hover};
}}

.muse-track-row-unavailable {{
    opacity: 0.55;
}}

/* Bottom Player Bar */
.muse-player-bar {{
    background-color: {bg_sidebar};
    color: {fg_primary};
    border-top: {border_px}px solid {border_color};
    padding: 10px 16px;
}}

/* Sliders / Scale */
scale.muse-scale trough {{
    background-color: {bg_surface};
    border: 2px solid {border_color};
    border-radius: 0px;
    min-height: 10px;
}}

scale.muse-scale highlight {{
    background-color: {accent_yellow};
    border-radius: 0px;
}}

scale.muse-scale slider {{
    background-color: {accent_mint};
    border: 2px solid {border_color};
    border-radius: 0px;
    min-width: 16px;
    min-height: 16px;
}}

/* Lyrics */
.muse-lyric-line {{
    background-color: transparent;
    background-image: none;
    border: 2px solid transparent;
    border-radius: 0px;
    box-shadow: none;
    color: {fg_muted};
    font-size: 17px;
    font-weight: 700;
    padding: 8px 14px;
}}

.muse-lyric-line:hover {{
    background-color: {row_hover};
    border-color: {border_color};
    color: {fg_primary};
}}

.muse-lyric-active {{
    background-color: {accent_yellow};
    background-image: none;
    color: {accent_yellow_fg};
    border: {border_px}px solid {border_color};
    border-radius: 0px;
    box-shadow: {shadow_px}px {shadow_px}px 0px {shadow_color};
    font-size: 20px;
    font-weight: 900;
    padding: 10px 14px;
}}
"#
    )
}
