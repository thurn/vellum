//! Design tokens: the spacing, type styles, sizes and colors that flat-layer screens are built
//! from (docs/vellum-3d.md, "Elements": styles come from design tokens). The build script writes
//! them from `data/design-tokens.json`. Every token of kind `color` there is a constant of
//! [`color`], and the file's `flat` object holds what only the flat layer uses. A new value is
//! added by editing that file alone. A token's `note` is its doc comment, so clippy's
//! `doc_markdown` is allowed on the generated modules.

/// Box shadows and drop shadows, each a list as CSS's `box-shadow` or a `filter`'s
/// `drop-shadow()`s give it.
#[allow(clippy::doc_markdown)]
pub mod shadow {
    use crate::paint::Shadow;

    include!(concat!(env!("OUT_DIR"), "/tokens/shadow.rs"));
}

/// Gradients, each as CSS's `linear-gradient()` or `radial-gradient()` gives it.
#[allow(clippy::doc_markdown)]
pub mod gradient {
    use crate::paint::{Extent, Gradient, Length, Stop};

    include!(concat!(env!("OUT_DIR"), "/tokens/gradient.rs"));
}

/// Gaps and padding, in logical points.
#[allow(clippy::doc_markdown)]
pub mod space {
    include!(concat!(env!("OUT_DIR"), "/tokens/space.rs"));
}

/// Type styles.
#[allow(clippy::doc_markdown)]
pub mod type_style {
    use crate::typography::TypeStyle;
    use crate::typography::fonts::Font;

    include!(concat!(env!("OUT_DIR"), "/tokens/type_style.rs"));
}

/// Fixed sizes, in logical points.
#[allow(clippy::doc_markdown)]
pub mod size {
    include!(concat!(env!("OUT_DIR"), "/tokens/size.rs"));
}

/// Numbers that are not sizes in points: the share a small button keeps, a quarter to round a
/// corner by, percent and the nanoseconds in a millisecond.
#[allow(clippy::doc_markdown, clippy::unreadable_literal)]
pub mod ratio {
    include!(concat!(env!("OUT_DIR"), "/tokens/ratio.rs"));
}

/// How long a flat-layer motion takes, in milliseconds.
#[allow(clippy::doc_markdown)]
pub mod duration {
    include!(concat!(env!("OUT_DIR"), "/tokens/duration.rs"));
}

/// Colors as RGBA, not premultiplied: each token of kind `color`, named for it in upper case
/// (`--surface-raised` is `SURFACE_RAISED`), then the flat layer's own (`PANEL`, `SECONDARY`), then
/// the effects' colors, which the web interface writes in `ui/src/stage/effects.css` rather than
/// as tokens. The colours that tell a state, such as a target arrow's or a picked card's, are
/// not here but in [`crate::palette::Palette`], so that a setting can swap them.
#[allow(clippy::doc_markdown)]
pub mod color {
    include!(concat!(env!("OUT_DIR"), "/tokens/color.rs"));

    /// The tint of a white streak: `white` in `TONES` (`ui/src/stage/light.ts`).
    pub const STREAK_WHITE: [u8; 4] = [255, 230, 158, 255];
    /// The tint of a blue streak: `blue` in `TONES`.
    pub const STREAK_BLUE: [u8; 4] = [64, 168, 245, 255];
    /// The tint of a black streak: `black` in `TONES`.
    pub const STREAK_BLACK: [u8; 4] = [153, 92, 214, 255];
    /// The tint of a red streak: `red` in `TONES`.
    pub const STREAK_RED: [u8; 4] = [242, 84, 43, 255];
    /// The orange of firebending's flames.
    pub const FIRE: [u8; 4] = [255, 132, 34, 255];
    /// The tint of a green streak: `green` in `TONES`.
    pub const STREAK_GREEN: [u8; 4] = [64, 191, 79, 255];
    /// The tint of a colorless streak: `pale` in `TONES`, which `TONE` in
    /// `ui/src/stage/flare.ts` falls back to for a look it does not name.
    pub const STREAK_COLORLESS: [u8; 4] = [219, 184, 117, 255];
    /// The tint of a damage streak: `ember` in `TONES`, which `TONE` names for damage.
    pub const DAMAGE: [u8; 4] = [255, 38, 10, 255];

    /// The wedge an attacker wears: the glow of `ember` in `TONES`, the tone `fighterLight`
    /// (`ui/src/stage/light.ts`) gives it.
    pub const WEDGE: [u8; 4] = [255, 38, 10, 255];
    /// The white-hot rim of an attacker's wedge: the core of `ember` in `TONES`.
    pub const WEDGE_HOT: [u8; 4] = [255, 204, 128, 255];
    /// The crescent a blocker wears: the glow of `gold` in `TONES`, the tone `fighterLight`
    /// gives it.
    pub const CRESCENT: [u8; 4] = [255, 168, 26, 255];
    /// Ember sparks drifting off an unblocked attacker's Enhanced chevron.
    pub const COMBAT_SPARK: [u8; 4] = [255, 206, 108, 255];
    /// Golden sparks drifting off a blocked attacker's Enhanced chevron.
    pub const COMBAT_SPARK_BLOCKED: [u8; 4] = [255, 232, 132, 220];
    /// The shadow behind the pale rim on Baseline keeps it visible on bright art.
    pub const SICKNESS_SHADE: [u8; 4] = [26, 40, 62, 255];
    /// Pale slate stands out against the dark table and dark art.
    pub const SICKNESS_SMOKE: [u8; 4] = [170, 184, 204, 255];
    /// The water round a stack item with a waterbend cost.
    pub const WATER: [u8; 4] = [104, 168, 226, 255];
    /// The light round a spell on the stack whose gift was promised.
    pub const GIFT: [u8; 4] = [64, 96, 255, 255];
    /// The rim round a phased-out permanent: a pale silver, apart from the cyan of a card that
    /// may be chosen.
    pub const PHASED_OUT: [u8; 4] = [216, 220, 240, 255];
    /// The rims round a prepared permanent: the blue of the lines Arena draws over it, deeper
    /// than the cyan of a card that may be chosen.
    pub const PREPARED: [u8; 4] = [112, 136, 255, 255];
    /// The field round a permanent whose station ability is on the stack.
    pub const STATION: [u8; 4] = [84, 158, 255, 255];
    /// A token's coin: the `--mark` of `.mark-token` in the same file.
    pub const COIN: [u8; 4] = [214, 210, 204, 255];
    /// The outer halo round a card shown away from the zone it is in: a cool violet, apart from
    /// the cyan of a card that may be played.
    pub const AWAY: [u8; 4] = [176, 140, 255, 150];
    /// The inner halo round the same card, a paler violet that leaves the purple outline
    /// (`AWAY_OUTLINE`) purple where the two meet.
    pub const AWAY_CORE: [u8; 4] = [150, 110, 255, 100];
    /// The pale violet of an object's name in the console, the inner halo's former tint.
    pub const OBJECT_REF: [u8; 4] = [236, 228, 255, 120];
    /// The solid outline round a card shown away from the zone it is in that the game marks
    /// so: a clear purple, apart from the cyan of a card that may be played.
    pub const AWAY_OUTLINE: [u8; 4] = [124, 48, 255, 255];
}

/// The colors of symbol discs and their glyphs, from `flat.symbol`.
#[allow(clippy::doc_markdown)]
pub mod symbol {
    include!(concat!(env!("OUT_DIR"), "/tokens/symbol.rs"));
}

/// The colors of the badges on a permanent (`table::badges`), from the web interface's CSS
/// rules for the same marks in `ui/src/design/components`. Each is RGBA, not premultiplied.
pub mod badge {
    /// The plaque's fill, by the card's frame: the `--bar` of `.frame-w`, `.frame-u`,
    /// `.frame-b`, `.frame-r` and `.frame-g` in `card-palettes.css`, then `.frame-m` for a
    /// card of two or more colors and `.frame-c` for a colorless one.
    pub const PLAQUE_WHITE: [u8; 4] = [0xe2, 0xdf, 0xda, 0xff];
    pub const PLAQUE_BLUE: [u8; 4] = [0xb9, 0xd3, 0xea, 0xff];
    pub const PLAQUE_BLACK: [u8; 4] = [0xb4, 0xad, 0xa8, 0xff];
    pub const PLAQUE_RED: [u8; 4] = [0xe0, 0xb4, 0xa0, 0xff];
    pub const PLAQUE_GREEN: [u8; 4] = [0xb6, 0xbc, 0xb0, 0xff];
    pub const PLAQUE_GOLD: [u8; 4] = [0xda, 0xb8, 0x72, 0xff];
    pub const PLAQUE_COLORLESS: [u8; 4] = [0xd0, 0xc7, 0xbc, 0xff];
    /// The plaque's border, `.card-pt`'s `border` in `card-frame.css`.
    pub const PLAQUE_BORDER: [u8; 4] = [0x14, 0x11, 0x0f, 0xff];
    /// The plate of a permanent's charge counters under its station symbols, and its edge: dark
    /// until the first symbol is reached and warm brown from then on. Read off Arena's Wedgelight
    /// Rammer and The Seriema (`lD1ugQMKlDo` 1:04:15.2, `T3rHEyTB-xw` 5:33.0).
    pub const STATION_PLATE: [u8; 4] = [0x20, 0x20, 0x22, 0xff];
    pub const STATION_PLATE_EDGE: [u8; 4] = [0x8e, 0x90, 0x94, 0xff];
    pub const STATION_PLATE_REACHED: [u8; 4] = [0x5a, 0x34, 0x20, 0xff];
    pub const STATION_PLATE_REACHED_EDGE: [u8; 4] = [0xf0, 0xc8, 0x9e, 0xff];
    /// A number on the plaque that reads as printed, `.card-pt b`'s `--pt-ink`.
    pub const PLAQUE_INK: [u8; 4] = [0x19, 0x21, 0x3a, 0xff];
    /// Numbers on the plaque that are printed but not in use now: grey, read off Arena's Rangers'
    /// Aetherhive and Reckoner Bankbuster (`4KQXE9AfCUs` 27:44.0, `E5Hzcz9AWLk` 50:36.0).
    pub const PLAQUE_IDLE_INK: [u8; 4] = [0x70, 0x6d, 0x69, 0xff];
    /// A counter badge's fill, the middle of `.mark-badge`'s gradient in `card-frame.css`.
    pub const COUNTER: [u8; 4] = [0x2b, 0x28, 0x24, 0xff];
    /// A counter's disc on a permanent: Arena's grey metal disc, its darker rim and its pale
    /// number, read off Arena's table in its 1080p recordings. A +1/+1 or -1/-1 counter's number keeps
    /// the bright `color::STAT_UP` or `color::STAT_DOWN` instead.
    pub const COUNTER_DISC: [u8; 4] = [0x64, 0x68, 0x6f, 0xff];
    pub const COUNTER_DISC_RIM: [u8; 4] = [0x22, 0x24, 0x28, 0xff];
    pub const COUNTER_DISC_INK: [u8; 4] = [0xf5, 0xf3, 0xf0, 0xff];
    /// The pile count's fill, border and ink, matching Arena's dark badge with a light rim and
    /// white text so it reads clearly over any card art.
    pub const COUNT: [u8; 4] = [0x18, 0x16, 0x14, 0xff];
    pub const COUNT_BORDER: [u8; 4] = [0xd8, 0xd4, 0xc8, 0xff];
    pub const COUNT_INK: [u8; 4] = [0xf5, 0xf3, 0xf0, 0xff];
    /// The panel under a permanent's note or chosen value, `.card-note`'s `background` in
    /// `card-frame.css`, whose text is `color::TYPE`.
    pub const NOTE: [u8; 4] = [0x1c, 0x1a, 0x17, 0xe6];
    /// A copy's "Copy" label, `.token-label` in `icon-button.css`: its fill, border and ink.
    pub const COPY: [u8; 4] = [0x42, 0x35, 0x24, 0xff];
    pub const COPY_BORDER: [u8; 4] = [0xc9, 0xb9, 0x8c, 0xff];
    pub const COPY_INK: [u8; 4] = [0xff, 0xf4, 0xd6, 0xff];
    /// The tile of an ability a permanent gained: its fill, border and glyph. Arena's tile is
    /// light blue with a dark glyph too.
    pub const ABILITY: [u8; 4] = [0x8f, 0xc9, 0xea, 0xff];
    pub const ABILITY_BORDER: [u8; 4] = [0x14, 0x11, 0x0f, 0xff];
    pub const ABILITY_INK: [u8; 4] = [0x14, 0x1c, 0x33, 0xff];
    /// The tile of an ability a permanent lost, and the stroke across its glyph.
    pub const ABILITY_LOST: [u8; 4] = [0xa9, 0xa5, 0x9e, 0xff];
    pub const ABILITY_LOST_STROKE: [u8; 4] = [0xb5, 0x1f, 0x1f, 0xff];
}
