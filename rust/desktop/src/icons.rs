//! The thin line icons from the artifacts (24 grid, stroke 1.3 to 2, round caps), served to GPUI's
//! `svg()` as assets. GPUI draws an SVG as a mask in the element's text colour.

use std::borrow::Cow;

/// (name, stroke width, inner SVG) for each icon. Paths are copied from the artifacts.
const LIST: &[(&str, f32, &str)] = &[
    // tab bar (Home artifact)
    ("home", 1.8, r#"<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>"#),
    ("queue", 1.8, r#"<path d="M5 7h14M5 12h14M5 17h9"/>"#),
    ("vault", 1.8, r#"<rect x="4" y="4" width="7" height="7" rx="2"/><rect x="13" y="4" width="7" height="7" rx="2"/><rect x="4" y="13" width="7" height="7" rx="2"/><rect x="13" y="13" width="7" height="7" rx="2"/>"#),
    ("settings", 1.8, r#"<path d="M12 3l7.5 4.3v9.4L12 21l-7.5-4.3V7.3z"/>"#),
    ("settings-fill", 1.8, r##"<path fill="#000" d="M12 3l7.5 4.3v9.4L12 21l-7.5-4.3V7.3z"/>"##),
    ("settings-hole", 1.8, r#"<circle cx="12" cy="12" r="3"/>"#),
    ("paste", 1.8, r#"<rect x="6" y="4.5" width="12" height="16" rx="2.5"/><path d="M9.5 4.5V3.8c0-.7.5-1.3 1.2-1.3h2.6c.7 0 1.2.6 1.2 1.3v.7M9.5 11h5M9.5 14.5h5"/>"#),
    ("dl", 2.2, r#"<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>"#),
    ("link", 1.8, r#"<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>"#),
    // pages
    ("back", 2., r#"<path d="M14.5 5.5 8 12l6.5 6.5"/>"#),
    ("down", 2., r#"<path d="M7 10l5 5 5-5"/>"#),
    ("more", 2.4, r#"<path d="M6 12h.01M12 12h.01M18 12h.01"/>"#),
    ("pause", 2., r#"<path d="M9 6v12M15 6v12"/>"#),
    ("play", 1.8, r#"<path d="M8 5.5v13l10.5-6.5z"/>"#),
    ("bolt", 2., r#"<path d="M13.5 3.5 6 13.5h5.5l-1 7 7.5-10h-5.5z"/>"#),
    ("copy", 1.8, r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2.5"/><path d="M15.5 5.5A1.5 1.5 0 0 0 14 4H6a2 2 0 0 0-2 2v8a1.5 1.5 0 0 0 1.5 1.5"/>"#),
    ("check", 2.8, r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#),
    ("x", 2., r#"<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>"#),
    ("plus", 2., r#"<path d="M12 5v14M5 12h14"/>"#),
    ("sort", 2., r#"<path d="M4 7h16M4 12h11M4 17h6"/>"#),
    ("search", 2., r#"<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.2-4.2"/>"#),
    ("folder", 1.8, r#"<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>"#),
    ("rules", 2.0, r#"<path d="M4.5 6.5h5a3 3 0 0 1 3 3v5a3 3 0 0 0 3 3h4M16.5 14.5l3 3-3 3M12.5 9.5a3 3 0 0 1 3-3h4M16.5 3.5l3 3-3 3"/>"#),
    ("folder-fill", 1.8, r##"<path fill="#000" d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>"##),
    ("bell", 1.6, r#"<path d="M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15zM10 21h4"/>"#),
    ("share", 1.8, r#"<path d="M12 15V4M7.5 8.5 12 4l4.5 4.5M5 13v5.5A1.5 1.5 0 0 0 6.5 20h11a1.5 1.5 0 0 0 1.5-1.5V13"/>"#),
    ("open", 1.8, r#"<path d="M14 5h5v5M19 5l-8 8M17 14v4.5a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 5 18.5v-9A1.5 1.5 0 0 1 6.5 8H11"/>"#),
    ("auto", 2., r#"<path d="M20 11a8 8 0 0 0-14.5-4.5M4 13a8 8 0 0 0 14.5 4.5"/><path d="M5 3v4h4M19 21v-4h-4"/>"#),
    ("pencil", 1.8, r#"<path d="M4.5 19.5l1-4.5L15.5 5a2.1 2.1 0 0 1 3 3l-10 10z"/><path d="M13.5 7l3 3"/>"#),
    ("palette", 1.8, r#"<path d="M12 3.5a8.5 8.5 0 0 0 0 17c1.1 0 1.6-.9 1.2-1.8-.5-1-.1-2.2 1.2-2.2H17a3.5 3.5 0 0 0 3.5-3.5c0-5.2-3.8-9.5-8.5-9.5z"/><circle cx="7.8" cy="11" r="1"/><circle cx="10.5" cy="7.5" r="1"/><circle cx="15" cy="8" r="1"/>"#),
    ("filter", 1.8, r#"<path d="M4 5h16l-6 7.5V19l-4 1.5v-8z"/>"#),
    // file types (Vault Line card)
    ("t-video", 1.3, r#"<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z"/>"#),
    ("t-audio", 1.3, r#"<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>"#),
    ("t-photo", 1.3, r#"<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.8"/><path d="M4 17.5l5-5 4 4 2.5-2.5 4.5 4.5"/>"#),
    ("t-gif", 1.3, r#"<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M8 10.5h-1.5v3H8v-1.3M11 10.5v3M14 13.5v-3h2.2M14 12h1.6"/>"#),
    ("t-playlist", 1.3, r#"<path d="M4 7h11M4 12h11M4 17h7"/><path d="M16.5 14.5v5l4.5-2.5z"/>"#),
    ("t-captions", 1.3, r#"<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M7 11h4M13 11h4M7 14.5h7"/>"#),
    ("t-file", 1.3, r#"<path d="M7 3.5h7l4 4v13H7z"/><path d="M14 3.5v4h4"/>"#),
    // settings rows (Settings artifact)
    ("wifi", 1.8, r#"<path d="M3.5 9.5a12 12 0 0 1 17 0M6.5 12.8a7.5 7.5 0 0 1 11 0M9.5 16a3 3 0 0 1 5 0"/><circle cx="12" cy="19" r=".8"/>"#),
    ("quality", 1.8, r#"<rect x="3" y="5.5" width="18" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z"/>"#),
    ("music", 1.8, r#"<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>"#),
    ("rule", 1.8, r#"<path d="M5 7h10M5 12h14M5 17h7"/><circle cx="18" cy="7" r="1.6"/>"#),
    ("clock", 1.8, r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>"#),
    ("ok", 1.8, r#"<circle cx="12" cy="12" r="8.5"/><path d="M8.5 12.2l2.3 2.3 4.7-4.8"/>"#),
    ("err", 1.8, r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.5M12 16v.2"/>"#),
    ("sound", 1.8, r#"<path d="M5 9.5h3l4-3.5v12l-4-3.5H5z"/><path d="M15.5 9a4 4 0 0 1 0 6"/>"#),
    ("mug", 1.8, r#"<path d="M5 10h11v6a4 4 0 0 1-4 4H9a4 4 0 0 1-4-4z"/><path d="M16 11.5h1.5a2.5 2.5 0 0 1 0 5H16M8.5 7V4.5M12.5 7V4.5"/>"#),
    ("motion", 1.8, r#"<path d="M4 12h3l2-5 4 10 2-5h5"/>"#),
    ("lock", 1.8, r#"<rect x="5" y="10.5" width="14" height="10" rx="2.5"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>"#),
    ("disk", 1.8, r#"<ellipse cx="12" cy="6.5" rx="7.5" ry="3"/><path d="M4.5 6.5v11c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3v-11M4.5 12c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3"/>"#),
    ("info", 1.8, r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5M12 8v.2"/>"#),
    ("engine", 1.8, r#"<rect x="5" y="5" width="14" height="14" rx="3"/><path d="M9 2.5v2.5M15 2.5v2.5M9 19v2.5M15 19v2.5M2.5 9h2.5M2.5 15h2.5M19 9h2.5M19 15h2.5"/>"#),
    ("doc", 1.8, r#"<path d="M7 3.5h7l4 4v13H7z"/><path d="M14 3.5v4h4M9.5 12h6M9.5 15.5h6"/>"#),
    ("subs", 1.8, r#"<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M7 11h4M13 11h4M7 14.5h7"/>"#),
];

pub fn svg_bytes(name: &str) -> Option<Vec<u8>> {
    let (_, w, inner) = LIST.iter().find(|(n, _, _)| *n == name)?;
    Some(
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round">{inner}</svg>"##
        )
        .into_bytes(),
    )
}

/// `icons/<name>.svg`
pub fn load(path: &str) -> Option<Cow<'static, [u8]>> {
    let name = path.strip_prefix("icons/")?.strip_suffix(".svg")?;
    svg_bytes(name).map(Cow::Owned)
}

pub fn names() -> impl Iterator<Item = String> {
    LIST.iter().map(|(n, _, _)| format!("icons/{n}.svg"))
}

/// The icon path for `svg().path(…)`.
pub fn path(name: &str) -> gpui::SharedString {
    format!("icons/{name}.svg").into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_icon_is_well_formed_svg() {
        for n in super::names() {
            let b = super::load(&n).unwrap();
            let s = std::str::from_utf8(&b).unwrap();
            assert!(s.starts_with("<svg") && s.ends_with("</svg>"), "{n}");
        }
        assert!(super::load("icons/nope.svg").is_none());
    }
}
