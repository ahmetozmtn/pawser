use std::env;

#[derive(Debug, PartialEq)]
pub enum Session {
    KdeWayland,
    GnomeWayland,
    X11,
    Unsupported,
}

pub fn current() -> Session {
    detect(
        &env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        &env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        env::var_os("WAYLAND_DISPLAY").is_some_and(|s| !s.is_empty())
            || env::var_os("WAYLAND_SOCKET").is_some(),
        env::var_os("DISPLAY").is_some_and(|s| !s.is_empty()),
    )
}

fn detect(desktop: &str, kind: &str, wayland: bool, x11: bool) -> Session {
    let has = |id| desktop.split(':').any(|part| part.eq_ignore_ascii_case(id));
    let kde = has("KDE");
    if kde == has("GNOME") {
        return Session::Unsupported;
    }
    match (kind, wayland, x11) {
        ("wayland" | "", true, _) if kde => Session::KdeWayland,
        ("wayland" | "", true, _) => Session::GnomeWayland,
        ("x11", false, true) => Session::X11,
        _ => Session::Unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_infer_native_x11_from_display() {
        for de in ["KDE", "ubuntu:GNOME"] {
            assert_eq!(detect(de, "x11", false, true), Session::X11);
            for (kind, wl) in [("wayland", false), ("x11", true), ("", false)] {
                assert_eq!(detect(de, kind, wl, true), Session::Unsupported);
            }
        }
        assert_eq!(detect("KDE", "wayland", true, true), Session::KdeWayland);
        assert_eq!(
            detect("GNOME", "wayland", true, true),
            Session::GnomeWayland
        );
        assert_eq!(detect("sway", "wayland", true, true), Session::Unsupported);
        assert_eq!(
            detect("KDE:GNOME", "wayland", true, false),
            Session::Unsupported
        );
    }
}
