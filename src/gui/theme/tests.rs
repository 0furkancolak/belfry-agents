use super::*;

const FONTS: Fonts = Fonts { text: "Text", monospace: "Mono" };

fn window_color(choice: ThemeChoice, system: WindowAppearance) -> Hsla {
    Theme::new(choice, system, FONTS).window
}

#[test]
fn the_system_decides_until_the_user_does() {
    let (light, dark) = (Theme::light(FONTS).window, Theme::dark(FONTS).window);
    assert_eq!(window_color(ThemeChoice::Automatic, WindowAppearance::Light), light);
    assert_eq!(window_color(ThemeChoice::Automatic, WindowAppearance::VibrantDark), dark);
    assert_eq!(window_color(ThemeChoice::Dark, WindowAppearance::Light), dark);
    assert_eq!(window_color(ThemeChoice::Light, WindowAppearance::Dark), light);
}

#[test]
fn text_is_readable_on_every_surface() {
    for theme in Theme::both() {
        for behind in [theme.window, theme.panel, theme.hover] {
            for text in [theme.text, theme.muted, theme.accent, theme.error, theme.warning] {
                let contrast = contrast(text, behind);
                assert!(contrast >= 4.5, "{text:?} on {behind:?}: {contrast}");
            }
        }
        assert!(contrast(theme.accent_text, theme.accent) >= 4.5);
    }
}

/// Contrast ratio as defined by WCAG, from 1 to 21.
fn contrast(first: Hsla, second: Hsla) -> f32 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn luminance(color: Hsla) -> f32 {
    let gpui::Rgba { r, g, b, .. } = color.into();
    let linear = |c: f32| if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}
