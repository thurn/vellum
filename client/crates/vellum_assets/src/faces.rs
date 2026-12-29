//! A match's faces as the asset workers prepare them (docs/vellum-3d.md, "Card faces",
//! "Preparation"). The host supplies the faces a match shows in [`FaceId`] order. Each face's
//! index is also its layer in the board-size texture array.

use std::fmt::Write as _;

use kit_base::atlas::FaceId;

/// Scryfall's card image host, which `card_records::image` puts before a face's path.
const IMAGES: &str = "https://cards.scryfall.io";
/// Scryfall's card back host, which `card_records` puts before the card back's path.
const BACKS: &str = "https://backs.scryfall.io";

/// The English scan path and cache key to use when a localized scan is missing on the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackScan {
    /// The English scan's path for `vellum_art::ArtCache::request`.
    pub scan: String,
    /// The English picture's identity in the compressed cache, with the same suffixes as
    /// [`MatchFace::key`], so English cache keys are unchanged.
    pub key: String,
}

/// One face of the match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchFace {
    /// The scan's path for `vellum_art::ArtCache::request`, such as
    /// `/large/front/a/b/ab12….jpg`, or `/backs/large/0/a/0aee….jpg` for the card back.
    pub scan: String,
    /// The picture's identity in the compressed cache: the printing's Scryfall id and the side,
    /// or `back-` and the card back's id.
    pub key: String,
    /// When `scan` names a localized printing, the English scan and cache key to use if the
    /// server does not have the localized image.
    pub fallback: Option<FallbackScan>,
    /// The name Vellum's drawn frame prints (always English).
    pub name: String,
    /// The face's colors as the card store gives them (`W`, `U`, `B`, `R`, `G`), which choose
    /// the drawn frame's palette.
    pub colors: Vec<String>,
    /// The words the drawn frame prints (always English).
    pub text: FaceText,
    /// For a face that shows an ability on the stack, the ability its plate says. A plate's
    /// English text stays English over a localized scan.
    pub plate: Option<Plate>,
    /// For a face whose cost a cost reduction changed, the mana cost its scan prints. The face
    /// is the scan with the current cost, `text.mana_cost`, drawn over the scan's cost corner
    /// (`frame::cost_over`). `None` when the scan's cost is the current one.
    pub printed_cost: Option<String>,
    /// For a face whose type line an effect changed, the type line its scan prints. The face is
    /// the scan with the current type line, `text.type_line`, drawn over the printed one
    /// (`frame::type_line_over`). `None` when the scan's type line is the current one.
    pub printed_type_line: Option<String>,
    /// For a copy whose exception names it, that name, drawn over the one its scan prints
    /// (`frame::title_over`).
    pub title: Option<String>,
    /// The option in the chooser or the announced modes on the stack. On the stack
    /// `text.rules` holds the full list so both scans and drawn frames can fade the rest.
    pub mode: Option<String>,
    /// The declared value of X for a spell on the stack (including a declared zero), shown as
    /// `X=<n>` at the top of the rules box, as Arena draws it (`3mqTSIHm4d4 3:58.5`,
    /// `FHDdnadkX70 6:20.0`, `0VsYGs88NXA 20:41.5`).
    pub declared_x: Option<u64>,
    /// For a card whose card-store layout is `adventure`, the Adventure half drawn in the lower
    /// box alongside the permanent's rules, and which box is active.
    pub adventure: Option<AdventureFace>,
    /// Whether the face shows one half of an Adventure or Omen card alone: Vellum's frame with
    /// that half's words around the art of the scan (`frame::inset_over`). With the card back's
    /// scan it is a face-down card (`is_face_down`).
    pub half: bool,
    /// For a split card's face, whether it shows the whole card or one half of it alone, made
    /// from the scan (`frame::half_over`).
    pub split: Option<SplitFace>,
}

impl MatchFace {
    /// Makes a worker input from an image URL and the details the fallback frame prints.
    #[must_use]
    pub fn from_image(
        image: &str,
        name: String,
        colors: Vec<String>,
        mut text: FaceText,
        mut plate: Option<Plate>,
        printed_cost: Option<String>,
    ) -> Self {
        // A trigger above a kicked spell showed the spell's price again. Arena shows only
        // the name on the trigger (FHDdnadkX70 at 37:02.5). Omit the cost on the drawn
        // frame and give the scan a full title overlay before making either cache key.
        if let Some(trigger) = &mut plate
            && trigger.kind == PlateKind::Triggered
            && !trigger.choice
            && !trigger.scroll
            && text.mana_cost.as_ref().is_some_and(|cost| !cost.is_empty())
        {
            text.mana_cost = None;
            trigger.title.get_or_insert_with(|| name.clone());
        }
        let (scan, mut key) = scan_and_key(image);
        key.push_str(&key_suffix(
            &colors,
            &text,
            plate.as_ref(),
            printed_cost.is_some(),
        ));
        Self {
            scan,
            key,
            fallback: None,
            name,
            colors,
            text,
            plate,
            printed_cost,
            printed_type_line: None,
            title: None,
            mode: None,
            declared_x: None,
            adventure: None,
            half: false,
            split: None,
        }
    }

    /// A single chosen mode can have the same words as its chooser option. The stack
    /// also shows the other modes, so its cache key includes the full list.
    #[must_use]
    pub fn with_mode(mut self, mode: Option<String>) -> Self {
        if let Some(words) = &mode {
            let mut suffix = format!("-mode-{:08x}", fnv(words));
            if let Some(printed) = self.text.rules.as_deref().filter(|s| *s != words) {
                let _ = write!(suffix, "-stack-{:08x}", fnv(printed));
            } else {
                // Older cached choices used the smaller printed rules font.
                suffix.push_str("-choice-v2");
            }
            self.key.push_str(&suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(&suffix);
            }
        }
        self.mode = mode;
        self
    }

    /// Sets the declared value of X for a spell on the stack. Each value has its own rendered
    /// face, so both cache keys include it.
    #[must_use]
    pub fn with_declared_x(mut self, declared_x: Option<u64>) -> Self {
        if let Some(x) = declared_x {
            let suffix = format!("-x-{x}");
            self.key.push_str(&suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(&suffix);
            }
        }
        self.declared_x = declared_x;
        self
    }

    /// Makes this face show its current type line over `printed`, the type line its scan prints,
    /// when an effect changed it. Each type line is a picture of its own, so both cache keys
    /// name it.
    #[must_use]
    pub fn with_printed_type_line(mut self, printed: Option<String>) -> Self {
        if printed.is_some() {
            let mut suffix = format!("-type-{:08x}", fnv(&self.text.type_line));
            self.printed_type_line = printed;
            if self.hides_stats() {
                // Older cached pictures of the same type line still show the printed stats.
                suffix.push_str("-no-stats");
            }
            self.key.push_str(&suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(&suffix);
            }
        }
        self
    }

    /// Whether this face hides its printed power and toughness: an effect changed its type line
    /// from a creature's to one that is not a creature's, as Hydro-Man, Fluid Felon's is while
    /// he is a land. A Vehicle's printed type line is not a creature's, so its face keeps them.
    #[must_use]
    pub fn hides_stats(&self) -> bool {
        let creature = |line: &str| {
            line.split(|c: char| !c.is_alphanumeric())
                .any(|word| word == "Creature")
        };
        self.text.power.is_some()
            && self.printed_type_line.as_deref().is_some_and(creature)
            && !creature(&self.text.type_line)
    }

    /// Makes this face show `title` over the name its scan prints. Each name is a picture of its
    /// own, so both cache keys name it.
    #[must_use]
    pub fn with_title(mut self, title: Option<String>) -> Self {
        if let Some(title) = &title {
            let suffix = format!("-name-{:08x}", fnv(title));
            self.key.push_str(&suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(&suffix);
            }
        }
        self.title = title;
        self
    }

    /// Sets the English fallback scan and cache key for a localized face.
    #[must_use]
    pub fn with_fallback(mut self, english_image: &str) -> Self {
        let (scan, mut key) = scan_and_key(english_image);
        key.push_str(&key_suffix(
            &self.colors,
            &self.text,
            self.plate.as_ref(),
            self.printed_cost.is_some(),
        ));
        self.fallback = Some(FallbackScan { scan, key });
        self
    }

    /// Each spell dims a different half of the same scan. Keep all three pictures distinct
    /// in the cache, including when the English scan stands in for a localized one.
    #[must_use]
    pub fn with_adventure(mut self, adventure: Option<AdventureFace>) -> Self {
        self.adventure = adventure;
        let suffix = match self.adventure_box() {
            Some(AdventureBox::Adventure) => "-inset",
            Some(AdventureBox::PermanentSpell) => "-permanent-spell",
            _ => return self,
        };
        self.key.push_str(suffix);
        if let Some(fallback) = &mut self.fallback {
            fallback.key.push_str(suffix);
        }
        self
    }

    /// Makes this face one half of an Adventure or Omen card alone, or a face-down card. Each half is a picture of its
    /// own, so both cache keys name it.
    #[must_use]
    pub fn with_half(mut self, half: bool) -> Self {
        self.half = half;
        if half {
            let suffix = if self.is_face_down() {
                // The faces of a face-down card share a name, and say different things of it.
                let part = |text: &Option<String>| text.clone().unwrap_or_default();
                let words = [
                    self.name.clone(),
                    self.text.type_line.clone(),
                    part(&self.text.mana_cost),
                    part(&self.text.rules),
                ];
                format!("-face-down-{:08x}", fnv(&words.join("\n")))
            } else {
                format!("-half-rules-{:08x}", fnv(&self.name))
            };
            self.key.push_str(&suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(&suffix);
            }
        }
        self
    }

    /// Whether this face stands for a card that is face down: Vellum's frame around the art of the
    /// card back's scan.
    #[must_use]
    pub fn is_face_down(&self) -> bool {
        self.half && self.scan.starts_with("/backs/")
    }

    /// Makes this face a split card's. The whole card is its scan as it is, and each half is a picture
    /// of its own, so both cache keys name it.
    #[must_use]
    pub fn with_split(mut self, split: Option<SplitFace>) -> Self {
        if let Some(SplitFace::Half { print, right }) = split {
            let suffix = match (print, right) {
                (SplitPrint::Sideways, false) => "-door-left",
                (SplitPrint::Sideways, true) => "-door-right",
                (SplitPrint::Aftermath, false) => "-aftermath-front",
                (SplitPrint::Aftermath, true) => "-aftermath",
            };
            self.key.push_str(suffix);
            if let Some(fallback) = &mut self.fallback {
                fallback.key.push_str(suffix);
            }
        }
        self.split = split;
        self
    }

    /// Which box of an Adventure card is active for this face, or `None` for other layouts.
    #[must_use]
    pub fn adventure_box(&self) -> Option<AdventureBox> {
        self.adventure.as_ref().map(|adventure| adventure.active)
    }

    /// Whether this face represents the Adventure spell half of an Adventure card.
    #[must_use]
    pub fn is_adventure_active(&self) -> bool {
        self.adventure_box() == Some(AdventureBox::Adventure)
    }
}

/// How a split card's scan prints its halves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitPrint {
    /// Both lie on their side: the left half below the right one.
    Sideways,
    /// The left half stands upright above the right one, which has aftermath and lies on its
    /// side.
    Aftermath,
}

/// How much of a split card a face shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitFace {
    /// The whole card, with what each half prints, the left one first.
    Whole(SplitPrint, Box<[SplitHalf; 2]>),
    /// The left or the right half alone, upright.
    Half { print: SplitPrint, right: bool },
}

/// What the drawn frame prints on one half of a split card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitHalf {
    pub name: String,
    pub colors: Vec<String>,
    pub text: FaceText,
}

/// Which box of an Adventure card's combined frame is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdventureBox {
    /// The whole card outside the stack.
    Permanent,
    /// The permanent spell on the stack.
    PermanentSpell,
    /// The Adventure spell face.
    Adventure,
}

/// The secondary Adventure face drawn in the lower-left box of an Adventure card's full frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdventureFace {
    /// The Adventure spell's name.
    pub name: String,
    /// The Adventure spell's colors (`W`, `U`, `B`, `R`, `G`), which choose the Adventure box's
    /// palette.
    pub colors: Vec<String>,
    /// The Adventure spell's mana cost, type line and rules text.
    pub text: FaceText,
    /// Which box of the combined frame is active for this lookup.
    pub active: AdventureBox,
}

/// Printed details the fallback frame draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FaceText {
    /// The mana cost in `{...}` notation.
    pub mana_cost: Option<String>,
    pub type_line: String,
    /// The rules text, one ability to a line, with symbols in `{...}` notation.
    pub rules: Option<String>,
    pub power: Option<String>,
    pub toughness: Option<String>,
    pub loyalty: Option<String>,
    /// Token frames use a pewter border.
    pub token: bool,
}

/// What a plate's label calls its ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlateKind {
    Triggered,
    Activated,
    /// A special action, labelled "Ability" as Arena labels plot's, or a static ability.
    Action,
}

/// The ability to print on a plate over a scan or a fallback frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plate {
    /// The face whose picture the plate covers.
    pub source: FaceId,
    /// What the plate's label calls the ability.
    pub kind: PlateKind,
    /// Whether the choice button's centered layout is used.
    pub choice: bool,
    /// Whether the picture is the scroll of a Saga with the source's art, which says no ability.
    pub scroll: bool,
    /// The size its words start at before they shrink to fit, in hundredths of an em, a twelfth of
    /// the face's width.
    pub rules_size: u8,
    /// The paragraph of rules text that says the ability.
    pub rules: String,
    /// The title drawn over the scan's printed name, where the ability has one of its own.
    pub title: Option<String>,
    /// The number drawn on a disc over the picture, for an ability that raises one.
    pub numeral: Option<u8>,
}

impl Plate {
    /// The printed loyalty cost and the effect after its colon. Other activated costs
    /// use symbols such as "{0}", even when no mana is due.
    pub(crate) fn loyalty(&self) -> Option<(&str, &str)> {
        if self.kind != PlateKind::Activated {
            return None;
        }
        let (cost, effect) = self.rules.split_once(": ")?;
        let amount = cost.strip_prefix(['+', '−', '-']);
        let signed = amount.is_some_and(|n| n == "X" || n.parse::<u8>().is_ok());
        (cost == "0" || signed).then_some((cost, effect))
    }

    /// Whether the picture is clear round its edge, where the table shows through.
    #[must_use]
    pub fn cut_out(&self) -> bool {
        self.choice || self.scroll
    }
}

/// Every face of a match, in [`FaceId`] order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MatchFaces {
    pub faces: Vec<MatchFace>,
}

impl MatchFaces {
    /// The face with this id.
    #[must_use]
    pub fn get(&self, face: FaceId) -> Option<&MatchFace> {
        self.faces.get(usize::from(face.0))
    }
}

/// The scan path and cache key of the scan at `image`, a URL that `card_records` made: a card
/// face's `https://cards.scryfall.io/large/<side>/<a>/<b>/<id>.jpg`, or the card back's
/// `https://backs.scryfall.io/large/<a>/<b>/<id>.jpg`.
fn scan_and_key(image: &str) -> (String, String) {
    let id = |path: &str| {
        let file = path.rsplit('/').next().unwrap_or(path);
        file.strip_suffix(".jpg").unwrap_or(file).to_owned()
    };
    if let Some(path) = image.strip_prefix(BACKS) {
        return (format!("/backs{path}"), format!("back-{}", id(path)));
    }
    let path = image.strip_prefix(IMAGES).unwrap_or(image);
    let side = path.split('/').nth(2).unwrap_or("front");
    (path.to_owned(), format!("{}-{side}", id(path)))
}

/// Key suffixes shared by a face's primary cache key and its English fallback key.
fn key_suffix(
    colors: &[String],
    text: &FaceText,
    plate: Option<&Plate>,
    cost_over: bool,
) -> String {
    let mut suffix = String::new();
    if cost_over {
        // A scan with a changed cost drawn over its corner is a picture of its own for each
        // cost.
        let cost = text.mana_cost.as_deref().unwrap_or("");
        let _ = write!(suffix, "-cost-{:08x}", fnv(cost));
    }
    if let Some(plate) = plate.filter(|plate| plate.scroll) {
        // The number goes up when the scroll is drawn differently.
        let family = crate::frame::family(colors, text);
        let _ = write!(suffix, "-scroll{family}-2");
        debug_assert!(!plate.choice, "a scroll is no choice");
    } else if let Some(plate) = plate {
        // A plate face shares its source's scan but is a picture of its own, in the look of
        // its source's frame family. A plate (an ability's English text drawn over a scan) stays
        // English over a localized scan.
        let kind = match plate.kind {
            PlateKind::Triggered => 't',
            PlateKind::Action => 's',
            PlateKind::Activated => 'a',
        };
        let family = crate::frame::family(colors, text);
        let _ = write!(suffix, "-plate-{kind}{family}-{:08x}", fnv(&plate.rules));
        if plate.loyalty().is_some() {
            suffix.push_str("-loyalty");
        }
        if let Some(title) = &plate.title {
            let _ = write!(suffix, "-title-{:08x}", fnv(title));
        }
        if let Some(numeral) = plate.numeral {
            let _ = write!(suffix, "-numeral{numeral}");
        }
        if plate.choice {
            suffix.push_str("-choice-cutout");
        }
        if plate.rules_size != 74 {
            // Left out at the size every plate had before it could differ, so that the pictures
            // cached then are still found.
            let _ = write!(suffix, "-size{}", plate.rules_size);
        }
    }
    suffix
}

/// A 32-bit FNV-1a hash of `text`, which tells plate faces of one scan apart in the compressed
/// cache, so that a changed ability text is drawn again.
fn fnv(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261_u32, |h, byte| {
        (h ^ u32::from(byte)).wrapping_mul(16_777_619)
    })
}
