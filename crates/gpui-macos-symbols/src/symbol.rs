//! Curated type-safe [`SfSymbol`] catalog plus `SfSymbol::custom(...)` escape hatch.

use gpui::SharedString;

/// Type-safe SF Symbol identifier.
///
/// Use one of the curated variants for IDE autocomplete and typo safety, or call
/// [`SfSymbol::custom`] for any other symbol installed on the user's macOS version.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SfSymbol {
    // Navigation & Chrome
    /// `chevron.left`
    ChevronLeft,
    /// `chevron.right`
    ChevronRight,
    /// `chevron.up`
    ChevronUp,
    /// `chevron.down`
    ChevronDown,
    /// `chevron.up.chevron.down`
    ChevronUpDown,
    /// `arrow.left`
    ArrowLeft,
    /// `arrow.right`
    ArrowRight,
    /// `arrow.up`
    ArrowUp,
    /// `arrow.down`
    ArrowDown,
    /// `arrow.clockwise`
    ArrowClockwise,
    /// `arrow.counterclockwise`
    ArrowCounterclockwise,
    /// `sidebar.left`
    SidebarLeft,
    /// `sidebar.right`
    SidebarRight,
    /// `macwindow`
    MacWindow,
    /// `house`
    House,
    /// `list.bullet`
    ListBullet,
    /// `square.grid.2x2`
    Grid2x2,

    // Actions & Editing
    /// `plus`
    Plus,
    /// `plus.circle.fill`
    PlusCircleFill,
    /// `minus`
    Minus,
    /// `xmark`
    Xmark,
    /// `xmark.circle.fill`
    XmarkCircleFill,
    /// `checkmark`
    Checkmark,
    /// `checkmark.circle.fill`
    CheckmarkCircleFill,
    /// `magnifyingglass`
    MagnifyingGlass,
    /// `gearshape`
    Gear,
    /// `gearshape.fill`
    GearFill,
    /// `slider.horizontal.3`
    Sliders,
    /// `trash`
    Trash,
    /// `pencil`
    Pencil,
    /// `square.and.pencil`
    Compose,
    /// `doc.on.doc`
    Copy,
    /// `scissors`
    Scissors,
    /// `paperclip`
    Paperclip,
    /// `square.and.arrow.up`
    Share,
    /// `arrow.down.circle`
    Download,
    /// `ellipsis`
    Ellipsis,
    /// `ellipsis.circle`
    EllipsisCircle,

    // Files & Folders
    /// `folder`
    Folder,
    /// `folder.fill`
    FolderFill,
    /// `doc`
    Doc,
    /// `doc.text`
    DocText,
    /// `archivebox`
    ArchiveBox,
    /// `externaldrive`
    ExternalDrive,
    /// `icloud`
    ICloud,
    /// `tray`
    Tray,

    // Appearance & Controls
    /// `sun.max.fill`
    SunMaxFill,
    /// `moon.fill`
    MoonFill,
    /// `circle.lefthalf.filled`
    HalfFilledCircle,
    /// `paintpalette.fill`
    PaintPaletteFill,
    /// `paintbrush.fill`
    PaintBrushFill,
    /// `sparkles`
    Sparkles,
    /// `wand.and.stars`
    WandAndStars,
    /// `eye`
    Eye,
    /// `eye.slash`
    EyeSlash,

    // Connectivity & Hardware
    /// `wifi`
    Wifi,
    /// `speaker.wave.3.fill`
    SpeakerWave3Fill,
    /// `battery.75percent`
    Battery75,
    /// `keyboard`
    Keyboard,
    /// `desktopcomputer`
    DesktopComputer,
    /// `laptopcomputer`
    LaptopComputer,
    /// `bolt.fill`
    BoltFill,

    // Status & Info
    /// `info.circle`
    InfoCircle,
    /// `exclamationmark.triangle.fill`
    WarningFill,
    /// `xmark.octagon.fill`
    ErrorFill,
    /// `questionmark.circle`
    QuestionCircle,
    /// `bell`
    Bell,
    /// `bell.fill`
    BellFill,
    /// `lock.fill`
    LockFill,
    /// `lock.open.fill`
    LockOpenFill,
    /// `shield.fill`
    ShieldFill,
    /// `star`
    Star,
    /// `star.fill`
    StarFill,
    /// `heart.fill`
    HeartFill,
    /// `bookmark.fill`
    BookmarkFill,
    /// `tag.fill`
    TagFill,
    /// `flag.fill`
    FlagFill,

    // Media & People
    /// `play.fill`
    PlayFill,
    /// `pause.fill`
    PauseFill,
    /// `stop.fill`
    StopFill,
    /// `person.circle`
    PersonCircle,
    /// `person.2`
    People,
    /// `terminal`
    Terminal,
    /// `curlybraces`
    CurlyBraces,
    /// `cpu`
    Cpu,
    /// `gauge.with.dots.needle.67percent`
    Gauge,
    /// `clock`
    Clock,
    /// `calendar`
    Calendar,

    /// Escape hatch for any system SF Symbol name not listed above.
    Custom(SharedString),
}

impl SfSymbol {
    /// Creates a custom SF Symbol by its Apple symbol name (e.g., `"sparkles.rectangle.stack"`).
    pub fn custom(name: impl Into<SharedString>) -> Self {
        Self::Custom(name.into())
    }

    /// Returns the underlying Apple SF Symbol name.
    pub fn name(&self) -> &str {
        match self {
            Self::ChevronLeft => "chevron.left",
            Self::ChevronRight => "chevron.right",
            Self::ChevronUp => "chevron.up",
            Self::ChevronDown => "chevron.down",
            Self::ChevronUpDown => "chevron.up.chevron.down",
            Self::ArrowLeft => "arrow.left",
            Self::ArrowRight => "arrow.right",
            Self::ArrowUp => "arrow.up",
            Self::ArrowDown => "arrow.down",
            Self::ArrowClockwise => "arrow.clockwise",
            Self::ArrowCounterclockwise => "arrow.counterclockwise",
            Self::SidebarLeft => "sidebar.left",
            Self::SidebarRight => "sidebar.right",
            Self::MacWindow => "macwindow",
            Self::House => "house",
            Self::ListBullet => "list.bullet",
            Self::Grid2x2 => "square.grid.2x2",

            Self::Plus => "plus",
            Self::PlusCircleFill => "plus.circle.fill",
            Self::Minus => "minus",
            Self::Xmark => "xmark",
            Self::XmarkCircleFill => "xmark.circle.fill",
            Self::Checkmark => "checkmark",
            Self::CheckmarkCircleFill => "checkmark.circle.fill",
            Self::MagnifyingGlass => "magnifyingglass",
            Self::Gear => "gearshape",
            Self::GearFill => "gearshape.fill",
            Self::Sliders => "slider.horizontal.3",
            Self::Trash => "trash",
            Self::Pencil => "pencil",
            Self::Compose => "square.and.pencil",
            Self::Copy => "doc.on.doc",
            Self::Scissors => "scissors",
            Self::Paperclip => "paperclip",
            Self::Share => "square.and.arrow.up",
            Self::Download => "arrow.down.circle",
            Self::Ellipsis => "ellipsis",
            Self::EllipsisCircle => "ellipsis.circle",

            Self::Folder => "folder",
            Self::FolderFill => "folder.fill",
            Self::Doc => "doc",
            Self::DocText => "doc.text",
            Self::ArchiveBox => "archivebox",
            Self::ExternalDrive => "externaldrive",
            Self::ICloud => "icloud",
            Self::Tray => "tray",

            Self::SunMaxFill => "sun.max.fill",
            Self::MoonFill => "moon.fill",
            Self::HalfFilledCircle => "circle.lefthalf.filled",
            Self::PaintPaletteFill => "paintpalette.fill",
            Self::PaintBrushFill => "paintbrush.fill",
            Self::Sparkles => "sparkles",
            Self::WandAndStars => "wand.and.stars",
            Self::Eye => "eye",
            Self::EyeSlash => "eye.slash",

            Self::Wifi => "wifi",
            Self::SpeakerWave3Fill => "speaker.wave.3.fill",
            Self::Battery75 => "battery.75percent",
            Self::Keyboard => "keyboard",
            Self::DesktopComputer => "desktopcomputer",
            Self::LaptopComputer => "laptopcomputer",
            Self::BoltFill => "bolt.fill",

            Self::InfoCircle => "info.circle",
            Self::WarningFill => "exclamationmark.triangle.fill",
            Self::ErrorFill => "xmark.octagon.fill",
            Self::QuestionCircle => "questionmark.circle",
            Self::Bell => "bell",
            Self::BellFill => "bell.fill",
            Self::LockFill => "lock.fill",
            Self::LockOpenFill => "lock.open.fill",
            Self::ShieldFill => "shield.fill",
            Self::Star => "star",
            Self::StarFill => "star.fill",
            Self::HeartFill => "heart.fill",
            Self::BookmarkFill => "bookmark.fill",
            Self::TagFill => "tag.fill",
            Self::FlagFill => "flag.fill",

            Self::PlayFill => "play.fill",
            Self::PauseFill => "pause.fill",
            Self::StopFill => "stop.fill",
            Self::PersonCircle => "person.circle",
            Self::People => "person.2",
            Self::Terminal => "terminal",
            Self::CurlyBraces => "curlybraces",
            Self::Cpu => "cpu",
            Self::Gauge => "gauge.with.dots.needle.67percent",
            Self::Clock => "clock",
            Self::Calendar => "calendar",

            Self::Custom(name) => name.as_ref(),
        }
    }

    /// A representative sample set useful for symbol browsers and previews.
    pub const SHOWCASE: &'static [SfSymbol] = &[
        Self::House,
        Self::MagnifyingGlass,
        Self::GearFill,
        Self::Sliders,
        Self::SidebarLeft,
        Self::FolderFill,
        Self::DocText,
        Self::ICloud,
        Self::Wifi,
        Self::SpeakerWave3Fill,
        Self::Battery75,
        Self::BoltFill,
        Self::SunMaxFill,
        Self::MoonFill,
        Self::PaintPaletteFill,
        Self::Sparkles,
        Self::CheckmarkCircleFill,
        Self::WarningFill,
        Self::ErrorFill,
        Self::InfoCircle,
        Self::BellFill,
        Self::LockFill,
        Self::ShieldFill,
        Self::StarFill,
        Self::HeartFill,
        Self::BookmarkFill,
        Self::TagFill,
        Self::Trash,
        Self::Share,
        Self::Download,
        Self::Terminal,
        Self::CurlyBraces,
        Self::Cpu,
        Self::DesktopComputer,
        Self::Keyboard,
        Self::Calendar,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_symbol_preserves_name() {
        let sym = SfSymbol::custom("sparkles.rectangle.stack");
        assert_eq!(sym.name(), "sparkles.rectangle.stack");
    }

    #[test]
    fn showcase_symbols_have_non_empty_names() {
        for sym in SfSymbol::SHOWCASE {
            assert!(!sym.name().is_empty());
        }
    }
}
