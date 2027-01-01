//! The icons of the flat layer, by id. Every part of the client names an icon by one of these
//! constants, so that the widgets track can draw them from one atlas.

use std::collections::BTreeMap;

use crate::input::{IconCell, PadButton};
use kit_frame::frame::Sprite;

pub use kit_base::atlas::IconId;

pub const GEAR: IconId = IconId(0);
pub const BUG: IconId = IconId(1);
pub const UNDO: IconId = IconId(2);
pub const LOG: IconId = IconId(3);
pub const CLOSE: IconId = IconId(4);
pub const SPEAKER: IconId = IconId(5);
pub const SPEAKER_OFF: IconId = IconId(6);
pub const FULL_CONTROL: IconId = IconId(7);
pub const PASS_ON: IconId = IconId(8);
pub const PLUS: IconId = IconId(9);
pub const MINUS: IconId = IconId(10);
/// Information about a setting.
pub const INFO: IconId = IconId(45);
/// The bug report's button that reports the whole window: four corners of a frame.
pub const WHOLE: IconId = IconId(40);
/// The phone's menu button, which opens the settings: three bars.
pub const MENU: IconId = IconId(41);
/// The lock a card wears in its corner (`table::badges`).
pub const LOCK: IconId = IconId(42);
/// An open book corner badge (`table::badges`).
pub const BOOK: IconId = IconId(43);
/// A rift star corner badge (`table::badges`).
pub const WARP: IconId = IconId(44);
/// Two stone peaks, the corner badge of an earthbent land (`table::badges`).
pub const EARTHBEND: IconId = IconId(46);
/// Three claw marks, the corner badge of a monstrous permanent (`table::badges`).
pub const MONSTROUS: IconId = IconId(47);
/// A chain of three links, the corner badge of a permanent that skips its next untap step
/// (`table::badges`). It stands for the blue chain MTG Arena draws across an exerted card.
pub const CHAIN: IconId = IconId(48);
/// A door and an outward arrow for leaving the application.
pub const EXIT: IconId = IconId(49);
/// A four-point reflection at the center of a divider.
pub const GLINT: IconId = IconId(50);
/// Two arrows pointing apart, left and right, on the pill of the slider under a tray fan that
/// scrolls, as Arena draws them on its search browser's slider.
pub const SCROLL_ARROWS: IconId = IconId(51);
/// Outline glyphs for the six preference sections.
pub const CARDS: IconId = IconId(52);
pub const MONITOR: IconId = IconId(53);
pub const ACCESSIBILITY: IconId = IconId(54);
pub const VOLUME: IconId = IconId(55);
pub const GLOBE: IconId = IconId(56);
pub const KEYBOARD: IconId = IconId(57);
pub const SECTION_SIDE: u16 = 25;
/// A snowflake, the mark on a stun counter's disc (`table::badges`).
pub const STUN: IconId = IconId(58);
/// A heater shield, the mark on a shield counter's disc (`table::badges`).
pub const SHIELD: IconId = IconId(59);
/// A twenty-sided die seen face on, which the die-roll notice draws above the result at
/// [`D20_SIDE`].
pub const D20: IconId = IconId(60);
/// The atlas size of the die icon, in logical points.
pub const D20_SIDE: u16 = kit_base::tokens::size::DIE as u16;
/// A saddle seen from the side, the corner badge of a saddled Mount (`table::badges`).
pub const SADDLED: IconId = IconId(61);
/// A wrench, the About page's button that opens the developer tools.
pub const WRENCH: IconId = IconId(62);
/// Outline marks for a host, a player and a computer opponent.
pub const CROWN: IconId = IconId(63);
pub const PERSON: IconId = IconId(64);
pub const CHIP: IconId = IconId(65);
/// Two linked loops for a web address.
pub const LINK: IconId = IconId(66);
/// A cut gem, the About page's button that opens the Amethyst design system gallery.
pub const AMETHYST: IconId = IconId(67);
/// A right-pointing Play triangle.
pub const PLAY: IconId = IconId(68);
/// A right-pointing triangle flush with its left edge, used as a speech-bubble pointer.
pub const CARET_RIGHT: IconId = IconId(69);
/// The atlas size of [`CARET_RIGHT`], in logical points.
pub const CARET_SIDE: u16 = 14;
/// A spider's web, the corner badge of a spell cast for its web-slinging cost (`table::badges`).
pub const WEB: IconId = IconId(70);
/// Two curling lines of wind, the corner badge of an airbent card (`table::badges`).
pub const AIRBEND: IconId = IconId(71);
/// A jagged crown, the corner badge of a card cast, or castable, for its mayhem cost
/// (`table::badges`).
pub const MAYHEM: IconId = IconId(72);
/// A tied parcel, the corner badge of a spell whose gift was promised (`table::badges`).
pub const GIFT: IconId = IconId(73);
/// A Dragon's head, the corner badge of a spell cast as an Omen (`table::badges`).
pub const OMEN: IconId = IconId(74);
/// A pawprint, the {P} that a mode of a card costs, drawn in a line of text in the text's color.
pub const PAWPRINT: IconId = IconId(75);
/// A battery cell, the tile of a permanent's unused exhaust abilities (`table::badges`).
pub const EXHAUST: IconId = IconId(76);
/// The chevrons beside a player's speed (`game_hud::hud::badges`): filled, outlined and, for the
/// phone's row of badges, small.
pub const SPEED_UP: IconId = IconId(77);
pub const SPEED_DOWN: IconId = IconId(78);
pub const SPEED_UP_OUTLINED: IconId = IconId(79);
pub const SPEED_DOWN_OUTLINED: IconId = IconId(80);
pub const SPEED_UP_SMALL: IconId = IconId(81);
pub const SPEED_DOWN_SMALL: IconId = IconId(82);
/// The atlas size of a chevron, in logical points.
pub const CHEVRON_SIDE: u16 = 34;
/// The atlas size of a small chevron, in logical points.
pub const SMALL_CHEVRON_SIDE: u16 = 16;
/// The spiked wheel of a spur, the corner badge of a plotted card (`table::badges`).
pub const PLOT: IconId = IconId(83);
/// A keyhole, over each locked half of a Room (`table::doors`).
pub const KEYHOLE: IconId = IconId(84);
/// The atlas size of [`KEYHOLE`], in logical points: it stands half as tall as its card.
pub const KEYHOLE_SIDE: u16 = 64;
/// A light bulb, the tile that says whether a Case is solved (`table::badges`).
pub const LAMP: IconId = IconId(85);
/// A face under a hat's brim, the suspected tile (`table::badges`).
pub const SUSPECTED: IconId = IconId(86);
/// Two links of a chain that has snapped, the corner badge of a card with escape
/// (`table::badges`).
pub const ESCAPE: IconId = IconId(87);
/// A horned mask split down the middle, the corner badge of a spell cast for its spectacle cost
/// (`table::badges`).
pub const SPECTACLE: IconId = IconId(88);
/// A wrench in a gear, the corner badge of a spell with improvise (`table::badges`).
pub const IMPROVISE: IconId = IconId(89);
/// A disc under an arch, the corner badge of a spell with a revolt ability (`table::badges`).
pub const REVOLT: IconId = IconId(90);
/// Four diamonds in a diamond, the badge of a card that counts a party (`table::badges`).
pub const PARTY: IconId = IconId(91);
/// The first of the controller buttons' icons, one for each of `PadButton::ALL` in its order,
/// which the Input settings show in the Controller column.
const PAD_FIRST: u16 = PARTY.0 + 1;
/// The atlas size of a controller button's icon, in logical points.
pub const PAD_SIDE: u16 = 24;

/// The icon of the controller button `button`.
#[must_use]
pub const fn pad_icon(button: PadButton) -> IconId {
    IconId(PAD_FIRST + button as u16)
}

/// The glyph on the tile of an ability that a permanent gained or lost (`table::badges`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AbilityIcon {
    /// A spread wing.
    Flying,
    /// An arrow rising to a bar.
    Reach,
    /// One sword.
    FirstStrike,
    /// Two crossed swords.
    DoubleStrike,
    /// An open eye.
    Vigilance,
    /// Two chevrons pointing ahead.
    Haste,
    /// An arrow breaking through a line.
    Trample,
    /// A horned mask.
    Menace,
    /// A heart.
    Lifelink,
    /// A skull.
    Deathtouch,
    /// A hexagon inside another.
    Hexproof,
    /// A shield with an inner ward ring.
    Ward,
    /// A hooded cloak.
    Shroud,
    /// A solid shield around a gem.
    Indestructible,
    /// A round shield with a cross.
    Protection,
    /// A castle tower.
    Defender,
    /// A sword beside a cross.
    CantAttack,
    /// A shield with a cross cut out of it.
    CantBlock,
    /// An arrow passing over a block.
    Evasion,
    /// A broken ring.
    Phasing,
    /// A four-pointed star.
    Other,
    /// A stroke drawn across a lost ability's icon.
    Lost,
}

/// The first of the ability tiles' icons, one for each of `AbilityIcon::ALL` in its order.
const ABILITY_FIRST: u16 = PAD_FIRST + PadButton::ALL.len() as u16;

impl AbilityIcon {
    pub const ALL: [AbilityIcon; 22] = [
        AbilityIcon::Flying,
        AbilityIcon::Reach,
        AbilityIcon::FirstStrike,
        AbilityIcon::DoubleStrike,
        AbilityIcon::Vigilance,
        AbilityIcon::Haste,
        AbilityIcon::Trample,
        AbilityIcon::Menace,
        AbilityIcon::Lifelink,
        AbilityIcon::Deathtouch,
        AbilityIcon::Hexproof,
        AbilityIcon::Ward,
        AbilityIcon::Shroud,
        AbilityIcon::Indestructible,
        AbilityIcon::Protection,
        AbilityIcon::Defender,
        AbilityIcon::CantAttack,
        AbilityIcon::CantBlock,
        AbilityIcon::Evasion,
        AbilityIcon::Phasing,
        AbilityIcon::Other,
        AbilityIcon::Lost,
    ];

    /// The icon's id. Its artwork is [`LOCK_SIDE`] wide in the atlas, as a corner badge's is.
    #[must_use]
    pub const fn id(self) -> IconId {
        IconId(ABILITY_FIRST + self as u16)
    }
}

/// The corner badges' icons, the counter marks, the exhaust tile's battery, a Case's lamp,
/// the suspected tile's face and the party badge's diamonds, each drawn at [`LOCK_SIDE`].
pub const CORNER_MARKS: [IconId; 23] = [
    LOCK, BOOK, WARP, EARTHBEND, MONSTROUS, CHAIN, STUN, SHIELD, SADDLED, WEB, AIRBEND, MAYHEM,
    GIFT, OMEN, EXHAUST, PLOT, LAMP, SUSPECTED, ESCAPE, SPECTACLE, IMPROVISE, REVOLT, PARTY,
];
/// The atlas size of the corner badges' icons, in logical points: large enough that a
/// table card drawn big on a Retina display still samples it at about one texel a pixel.
pub const LOCK_SIDE: u16 = 24;

/// The icon of each step stop, filled, in the order of the web interface's `STEP_STOPS`
/// (`ui/src/components/Steps.tsx`): untap, upkeep, draw, first main, beginning of combat,
/// attackers, blockers, damage, end of combat, second main, end step and cleanup. The web draws
/// a step's icon filled where the player stops in it.
pub const STEPS: [IconId; 12] = steps(0);

/// The same icons outlined, each with the id after its filled one, which the web draws where
/// the player does not stop.
pub const STEPS_OUTLINED: [IconId; 12] = steps(1);

/// The icon of each phase, in the order of the web interface's `PhaseTracker`
/// (`ui/src/components/Controls.tsx`): beginning, first main, combat, second main and end.
pub const PHASES: [IconId; 5] = [IconId(35), IconId(36), IconId(37), IconId(38), IconId(39)];

/// The atlas size of a phase tracker icon, in logical points.
pub const PHASE_SIDE: u16 = 32;

/// The atlas size of an icon button's glyph and of a step icon, in logical points
/// (`.icon-button > svg`, icon-button.css).
pub const BUTTON_SIDE: u16 = 22;

/// The atlas size of full control's mark, in logical points (`.full-control svg`,
/// controls.css).
pub const FULL_CONTROL_SIDE: u16 = 28;

/// The size in logical points that the atlas holds for a widget icon. It matches the
/// icon's artwork in `crate::art::icons::ALL`.
#[must_use]
pub const fn atlas_size(icon: IconId) -> u16 {
    if icon.0 == FULL_CONTROL.0 {
        FULL_CONTROL_SIDE
    } else if icon.0 == D20.0 {
        D20_SIDE
    } else if icon.0 == KEYHOLE.0 {
        KEYHOLE_SIDE
    } else if icon.0 == CARET_RIGHT.0 {
        CARET_SIDE
    } else if icon.0 >= SPEED_UP.0 && icon.0 <= SPEED_DOWN_OUTLINED.0 {
        CHEVRON_SIDE
    } else if icon.0 == SPEED_UP_SMALL.0 || icon.0 == SPEED_DOWN_SMALL.0 {
        SMALL_CHEVRON_SIDE
    } else if is_corner_mark(icon) || is_ability(icon) {
        LOCK_SIDE
    } else if icon.0 >= PHASES[0].0 && icon.0 <= PHASES[4].0 {
        PHASE_SIDE
    } else if icon.0 >= PAD_FIRST && icon.0 < PAD_FIRST + PadButton::ALL.len() as u16 {
        PAD_SIDE
    } else if icon.0 >= CARDS.0 && icon.0 <= KEYBOARD.0 {
        SECTION_SIDE
    } else {
        BUTTON_SIDE
    }
}

/// Whether `icon` is one of [`CORNER_MARKS`].
const fn is_corner_mark(icon: IconId) -> bool {
    let mut i = 0;
    while i < CORNER_MARKS.len() {
        if CORNER_MARKS[i].0 == icon.0 {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `icon` is one of [`AbilityIcon`]'s.
const fn is_ability(icon: IconId) -> bool {
    icon.0 >= ABILITY_FIRST && icon.0 < ABILITY_FIRST + AbilityIcon::ALL.len() as u16
}

/// The step icons from id 11, filled and outlined in turn, offset by `outlined`.
const fn steps(outlined: u16) -> [IconId; 12] {
    let mut ids = [IconId(0); 12];
    let mut i = 0;
    while i < 12 {
        ids[i] = IconId(11 + 2 * i as u16 + outlined);
        i += 1;
    }
    ids
}

/// Where each rasterized icon is in the atlas, by icon and size in logical points
/// (docs/vellum-3d.md, "The frame": the `Icon` material). `Input::Assets` fills it. An icon is
/// drawn over a box of its size in points whatever the pixel size of its cell, so when the
/// display's scale changes, the cells of the old scale are drawn scaled until the new ones
/// arrive and replace them.
#[derive(Debug, Default)]
pub struct Icons {
    /// By icon, size and shadow (`IconCell::shadow`), 0 for the icon itself.
    table: BTreeMap<(IconId, u16, u8), Sprite>,
}

impl Icons {
    /// Records the icons of an atlas page that is ready.
    pub fn add(&mut self, page: u16, cells: &[IconCell]) {
        for cell in cells {
            let sprite = Sprite {
                page,
                rect: cell.rect,
            };
            self.table
                .insert((cell.icon, cell.size, cell.shadow), sprite);
        }
    }

    /// Where `icon` at `size` logical points is, if a page holds it.
    #[must_use]
    pub fn get(&self, icon: IconId, size: u16) -> Option<Sprite> {
        self.shadow(icon, size, 0)
    }

    /// Where the cell `shadow` (`IconCell::shadow`) of one of the drop shadows of `icon` at
    /// `size` logical points is, if a page holds it.
    #[must_use]
    pub fn shadow(&self, icon: IconId, size: u16, shadow: u8) -> Option<Sprite> {
        self.table.get(&(icon, size, shadow)).copied()
    }
}

/// One layer of an icon assembled from several atlas cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconLayer {
    pub icon: IconId,
    /// The cell's rectangle in artwork units.
    pub view: [f32; 4],
    pub color: [u8; 4],
    /// Draw this layer only when the icon is highlighted.
    pub highlight: bool,
    /// Clockwise degrees this cell turns about its center over the float's animation.
    pub rotation: f32,
}

/// An icon whose atlas cells are drawn in order, each at its own box in the artwork.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayeredIcon {
    pub layers: &'static [IconLayer],
    /// The artwork's top left corner, relative to the origin of its layers.
    pub origin: [f32; 2],
    /// Logical points per artwork unit.
    pub scale: f32,
    pub highlighted: bool,
    /// Whether the Enhanced tier draws a procedural effect in place of the highlighted layers:
    /// they are then drawn only in the Baseline tier, as records of that tier alone.
    pub highlight_baseline_only: bool,
}

/// The width in logical points of a cell `units` wide drawn at `scale` points to a unit: a
/// whole number of points, the size an icon is keyed by.
#[must_use]
pub fn cell_width(units: f32, scale: f32) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a cell is a few hundred points wide"
    )]
    let width = (units * scale).round().max(1.0) as u16;
    width
}
