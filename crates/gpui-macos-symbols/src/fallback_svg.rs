//! Cross-platform SVG fallback icon mapping for non-macOS targets.
//!
//! When running on Linux or Windows where native Apple SF Symbols are unavailable,
//! [`fallback_svg_body`] returns clean, original 24×24 vector SVG geometry styled with
//! `currentColor` so icons match the surrounding theme tint and optical size.

use crate::symbol::SfSymbol;

/// Returns the inner SVG markup (for a `viewBox="0 0 24 24"` canvas) corresponding
/// to `symbol`.
///
/// All paths use `currentColor` so the icon inherits the requested foreground tint.
pub fn fallback_svg_body(symbol: &SfSymbol) -> &'static str {
    match symbol {
        SfSymbol::ChevronUp => r#"<path d="M6 15l6-6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::ChevronDown => r#"<path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::ChevronLeft => r#"<path d="M15 6l-6 6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::ChevronRight => r#"<path d="M9 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Checkmark => r#"<path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::CheckmarkCircleFill => r#"<circle cx="12" cy="12" r="10" fill="currentColor"/><path d="M7.5 12.5l3 3 6-6" fill="none" stroke="white" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Xmark => r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
        SfSymbol::InfoCircle => r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 11v5M12 7.5h.01" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
        SfSymbol::WarningFill => r#"<path d="M12 3L2.5 20h19L12 3z" fill="currentColor"/><path d="M12 9.5v4.5M12 17h.01" fill="none" stroke="white" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::ErrorFill => r#"<circle cx="12" cy="12" r="10" fill="currentColor"/><path d="M8.5 8.5l7 7M15.5 8.5l-7 7" fill="none" stroke="white" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::MagnifyingGlass => r#"<circle cx="11" cy="11" r="7" fill="none" stroke="currentColor" stroke-width="2"/><path d="M16.5 16.5L21 21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::Calendar => r#"<rect x="3" y="5" width="18" height="16" rx="2.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M3 10h18M8 3v4M16 3v4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::Trash => r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Share => r#"<path d="M12 3v12M8 7l4-4 4 4M5 12v7a2 2 0 002 2h10a2 2 0 002-2v-7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Download => r#"<path d="M12 3v12M8 11l4 4 4-4M5 19h14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Terminal => r#"<rect x="3" y="4" width="18" height="16" rx="2.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M7 9l4 3-4 3M13 15h4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::CurlyBraces => r#"<path d="M9 4c-2 0-3 1-3 3v3c0 1.2-1 2-2 2 1 0 2 .8 2 2v3c0 2 1 3 3 3M15 4c2 0 3 1 3 3v3c0 1.2 1 2 2 2-1 0-2 .8-2 2v3c0 2-1 3-3 3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
        SfSymbol::Cpu => r#"<rect x="7" y="7" width="10" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::DesktopComputer => r#"<rect x="3" y="4" width="18" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M8 20h8M12 16v4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::Keyboard => r#"<rect x="2" y="6" width="20" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M6 10h1M10 10h1M14 10h1M18 10h0M7 14h10" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        SfSymbol::BookmarkFill => r#"<path d="M6 4a2 2 0 012-2h8a2 2 0 012 2v17l-6-4-6 4V4z" fill="currentColor"/>"#,
        SfSymbol::TagFill => r#"<path d="M3 12V5a2 2 0 012-2h7l9 9-9 9-9-9z" fill="currentColor"/><circle cx="7.5" cy="7.5" r="1.5" fill="white"/>"#,
        _ => r#"<rect x="5" y="5" width="14" height="14" rx="4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-dasharray="3 2"/>"#,
    }
}

/// Wraps [`fallback_svg_body`] in a complete `<svg>` document string.
pub fn fallback_svg(symbol: &SfSymbol) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">{}</svg>"#,
        fallback_svg_body(symbol)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_svg_returns_valid_svg_envelope() {
        let symbols = [
            SfSymbol::ChevronUp,
            SfSymbol::ChevronDown,
            SfSymbol::ChevronLeft,
            SfSymbol::ChevronRight,
            SfSymbol::Checkmark,
            SfSymbol::CheckmarkCircleFill,
            SfSymbol::Xmark,
            SfSymbol::InfoCircle,
            SfSymbol::WarningFill,
            SfSymbol::ErrorFill,
            SfSymbol::MagnifyingGlass,
            SfSymbol::Calendar,
            SfSymbol::Trash,
            SfSymbol::Share,
            SfSymbol::Download,
            SfSymbol::Terminal,
            SfSymbol::CurlyBraces,
            SfSymbol::Cpu,
            SfSymbol::DesktopComputer,
            SfSymbol::Keyboard,
            SfSymbol::BookmarkFill,
            SfSymbol::TagFill,
            SfSymbol::custom("unknown.symbol.test"),
        ];

        for sym in symbols {
            let doc = fallback_svg(&sym);
            assert!(doc.starts_with("<svg "), "missing <svg> for {}", sym.name());
            assert!(doc.ends_with("</svg>"), "missing </svg> for {}", sym.name());
            assert!(
                doc.contains("viewBox=\"0 0 24 24\""),
                "missing viewBox for {}",
                sym.name()
            );
            assert!(
                doc.contains("currentColor"),
                "missing currentColor for {}",
                sym.name()
            );
        }
    }

    #[test]
    fn distinct_core_icons_produce_distinct_svg() {
        assert_ne!(
            fallback_svg_body(&SfSymbol::ChevronUp),
            fallback_svg_body(&SfSymbol::ChevronDown)
        );
        assert_ne!(
            fallback_svg_body(&SfSymbol::Checkmark),
            fallback_svg_body(&SfSymbol::Xmark)
        );
        assert_ne!(
            fallback_svg_body(&SfSymbol::WarningFill),
            fallback_svg_body(&SfSymbol::ErrorFill)
        );
    }
}
