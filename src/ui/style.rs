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
    provider.load_from_data(&css);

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
    transition: background-color 110ms ease-out, box-shadow 90ms ease-out, transform 90ms ease-out;
}}

.muse-nav-btn:hover {{
    background-color: {row_hover};
    transform: translate(-1px, -1px);
}}

.muse-nav-btn:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: transform 110ms ease-out, box-shadow 110ms ease-out, background-color 110ms ease-out;
}}

button.muse-card:hover {{
    background-color: {row_hover};
    transform: translate(-2px, -2px);
}}

button.muse-card:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: background-color 100ms ease-out, box-shadow 80ms ease-out, transform 80ms ease-out;
}}

.muse-btn:hover {{
    background-color: {row_hover};
    transform: translate(-1px, -1px);
}}

.muse-btn:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: background-color 100ms ease-out, box-shadow 80ms ease-out, transform 80ms ease-out;
}}

.muse-btn-primary:hover {{
    background-color: {accent_mint};
    color: #111111;
    transform: translate(-1px, -1px);
}}

.muse-btn-primary:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: background-color 100ms ease-out, box-shadow 80ms ease-out, transform 80ms ease-out;
}}

.muse-btn-mint:hover {{
    transform: translate(-1px, -1px);
}}

.muse-btn-mint:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: background-color 100ms ease-out, box-shadow 80ms ease-out, transform 80ms ease-out;
}}

.muse-btn-danger:hover {{
    transform: translate(-1px, -1px);
}}

.muse-btn-danger:active {{
    box-shadow: {shadow_active_px}px {shadow_active_px}px 0px {shadow_color};
    transform: translate(2px, 2px);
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
    transition: background-color 100ms ease-out, transform 100ms ease-out, box-shadow 100ms ease-out;
}}

.muse-track-row:hover {{
    background-color: {row_hover};
    transform: translate(-2px, -1px);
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
    transition: background-color 150ms ease-out, color 150ms ease-out, border-color 150ms ease-out, box-shadow 150ms ease-out, transform 150ms ease-out;
}}

.muse-lyric-line:hover {{
    background-color: {row_hover};
    border-color: {border_color};
    color: {fg_primary};
    transform: translateX(4px);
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
    transform: translate(-2px, -2px);
    animation: muse-lyric-pop 200ms cubic-bezier(0.22, 1, 0.36, 1);
    transition: background-color 150ms ease-out, color 150ms ease-out, box-shadow 150ms ease-out, transform 150ms ease-out;
}}

/* === KEYFRAME ANIMATIONS === */

@keyframes muse-lyric-pop {{
    0% {{
        opacity: 0.72;
        transform: translateX(-8px) scale(0.98);
    }}
    65% {{
        opacity: 1.0;
        transform: translate(-3px, -3px) scale(1.01);
    }}
    100% {{
        opacity: 1.0;
        transform: translate(-2px, -2px) scale(1.0);
    }}
}}

@keyframes muse-slide-next {{
    0% {{
        opacity: 0.25;
        transform: translateX(22px);
    }}
    100% {{
        opacity: 1.0;
        transform: translateX(0px);
    }}
}}

@keyframes muse-slide-prev {{
    0% {{
        opacity: 0.25;
        transform: translateX(-22px);
    }}
    100% {{
        opacity: 1.0;
        transform: translateX(0px);
    }}
}}

@keyframes muse-stamp-in {{
    0% {{
        opacity: 0.4;
        transform: scale(0.92) translate(3px, 3px);
    }}
    70% {{
        opacity: 1.0;
        transform: scale(1.02) translate(-1px, -1px);
    }}
    100% {{
        opacity: 1.0;
        transform: scale(1.0) translate(0px, 0px);
    }}
}}

@keyframes muse-row-enter {{
    0% {{
        opacity: 0.0;
        transform: translateY(10px);
    }}
    100% {{
        opacity: 1.0;
        transform: translateY(0px);
    }}
}}

.muse-skip-next {{
    animation: muse-slide-next 210ms cubic-bezier(0.22, 1, 0.36, 1);
}}

.muse-skip-prev {{
    animation: muse-slide-prev 210ms cubic-bezier(0.22, 1, 0.36, 1);
}}

.muse-art-pop {{
    animation: muse-stamp-in 240ms cubic-bezier(0.22, 1, 0.36, 1);
}}

.muse-row-enter {{
    animation: muse-row-enter 180ms cubic-bezier(0.22, 1, 0.36, 1);
}}

/* Neobrutalist Playing Equalizer Bars */
.muse-eq {{
    padding: 2px;
}}

.muse-eq-bar {{
    background-color: {fg_muted};
    border: 1px solid {border_color};
    border-radius: 0px;
    min-height: 4px;
    transform-origin: bottom center;
    transform: scaleY(0.25);
    transition: background-color 140ms ease-out, transform 140ms ease-out;
}}

.muse-eq-playing .muse-eq-bar {{
    background-color: {accent_yellow};
}}

.muse-eq-playing .muse-eq-bar-1 {{
    animation: muse-eq-bounce-1 520ms infinite alternate ease-in-out;
}}

.muse-eq-playing .muse-eq-bar-2 {{
    background-color: {accent_mint};
    animation: muse-eq-bounce-2 410ms infinite alternate ease-in-out;
}}

.muse-eq-playing .muse-eq-bar-3 {{
    background-color: {accent_coral};
    animation: muse-eq-bounce-3 480ms infinite alternate ease-in-out;
}}

.muse-eq-playing .muse-eq-bar-4 {{
    background-color: {accent_yellow};
    animation: muse-eq-bounce-4 370ms infinite alternate ease-in-out;
}}

@keyframes muse-eq-bounce-1 {{
    0%   {{ transform: scaleY(0.25); }}
    100% {{ transform: scaleY(1.0); }}
}}

@keyframes muse-eq-bounce-2 {{
    0%   {{ transform: scaleY(0.35); }}
    100% {{ transform: scaleY(0.95); }}
}}

@keyframes muse-eq-bounce-3 {{
    0%   {{ transform: scaleY(0.2); }}
    100% {{ transform: scaleY(0.85); }}
}}

@keyframes muse-eq-bounce-4 {{
    0%   {{ transform: scaleY(0.4); }}
    100% {{ transform: scaleY(1.0); }}
}}
"#
    )
}
