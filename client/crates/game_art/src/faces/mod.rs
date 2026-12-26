//! The faces a match can show and the texture-array layers they have landed in (docs/vellum-3d.md,
//! "Card faces"). The client makes the [`FaceList`] when the match loads, from the card store's
//! records of every card and token the match can show. A face's index in the list is its
//! [`FaceId`]. The host reads the list (`Client::faces`) so that its asset workers prepare each
//! face, and each worker reports the layer a face landed in as an `AssetReady::Face`.

mod adventure;
mod cost;
mod custom;
mod doors;
mod dynamic;
mod face_down;
mod transform;
pub use face_down::{casts_face_down, is_face_down_spell};
mod faceless;
mod held;
mod in_view;
mod names;
pub use in_view::in_hand_fan;
pub use names::name_hash;
mod plates;
mod read_whole;
pub use read_whole::{READ_WHOLE, ReadWhole};
mod rooms;

use std::collections::BTreeMap;

use self::adventure::entry_adventure;
pub use self::adventure::{AdventureBox, AdventureFace};
use self::cost::cost_value;
use self::custom::CustomPlate;
pub use self::doors::{RoomFace, RoomHalf};
use self::dynamic::ChangedFace;
pub use self::dynamic::stack_items;
pub use self::dynamic::{declared_x, dims_unused_lines, stack_spell_x};

use vellum_protocol::card_records::{CardEntry, CardFace, CardRecords, PrintingIx};
use vellum_protocol::protocol::{
    ObjectView, PlayerView, StackItem, ZoneName, is_activated_ability_paragraph,
    is_triggered_ability_paragraph,
};

use kit_base::data::effect::{SettleKind, SubjectColors};
use kit_ui::input::{AssetReady, FaceId, FaceSize};

/// The card back's [`FaceId`]: always the first face.
pub const CARD_BACK: FaceId = FaceId(0);

/// One distinct picture of the match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedFace {
    /// The picture's full-size scan on Scryfall, which also identifies it: two names that show
    /// the same scan share one face.
    pub image: String,
    /// The card and face names that show this picture; the first is drawn on a placeholder.
    /// Empty for the card back.
    pub names: Vec<String>,
    /// The face's colors as the card store gives them (`W`, `U`, `B`, `R`, `G`).
    pub colors: Vec<String>,
    /// The power and toughness printed on the face, when both are numbers: a battlefield
    /// plaque inks a value raised or lowered against them.
    pub printed: Option<[i32; 2]>,
    /// What Vellum's drawn frame prints on the face when its scan has not been downloaded.
    pub text: PrintedText,
    /// For a face that shows one ability on the stack, which ability: its source's picture
    /// wearing a plate that says the ability. `None` for a card's own face.
    pub plate: Option<Plate>,
    /// For a face whose cost a cost reduction changed, the mana cost its scan prints: the face
    /// is the scan with the current cost, `text.mana_cost`, drawn over the scan's cost corner.
    /// `None` for a face whose cost is the printed one. The inspector shows text-changing effects.
    pub printed_cost: Option<String>,
    /// For a face whose type line an effect changed, the type line its scan prints: the face is
    /// the scan with the current type line, `text.type_line`, drawn over the printed one, as a
    /// copy of a Zombie made by Mockingbird is a Zombie Bird. `None` when the type line is the
    /// printed one.
    pub printed_type_line: Option<String>,
    /// The name a copy's exception gives it, drawn in place of the printed one.
    pub title: Option<String>,
    /// The option shown in the chooser or the announced modes on the stack. On the stack,
    /// `text.rules` retains the full list so the renderer can fade unchosen modes
    /// and the line of a keyword that the spell was not cast with.
    pub mode: Option<String>,
    /// The declared value of X for a spell on the stack (including a declared zero), shown as
    /// `X=<n>` at the top of the rules box.
    pub declared_x: Option<u64>,
    /// For a card whose card-store layout is `adventure`, the Adventure half drawn in the lower
    /// box alongside the permanent's rules, and which box is active for this lookup.
    pub adventure: Option<AdventureFace>,
    /// Whether the face shows one half of an Adventure or Omen card alone, as the chooser of ways
    /// to cast it does, or a card that is face down: Vellum's frame with that half's words around
    /// the art of the card's scan, or of the card back's.
    pub half: bool,
    /// For a Room's face, whether it shows the whole card or one half of it alone.
    pub room: Option<RoomFace>,
}

impl ListedFace {
    /// Maps card-store color codes to the colors the effect palette understands.
    #[must_use]
    pub fn effect_colors(&self) -> SubjectColors {
        self.colors
            .iter()
            .fold(SubjectColors::NONE, |colors, code| {
                colors.union(match code.as_str() {
                    "W" => SubjectColors::WHITE,
                    "U" => SubjectColors::BLUE,
                    "B" => SubjectColors::BLACK,
                    "R" => SubjectColors::RED,
                    "G" => SubjectColors::GREEN,
                    _ => SubjectColors::NONE,
                })
            })
    }
}

/// Chooses landing dust by mana value and whether the card has flying.
#[must_use]
pub const fn landing_kind(mana_value: Option<u32>, flying: bool) -> SettleKind {
    match (mana_value, flying) {
        (Some(6..), false) => SettleKind::Large,
        (Some(4..=5), false) => SettleKind::Medium,
        (_, false) => SettleKind::Small,
        (Some(6..), true) => SettleKind::AirborneLarge,
        (Some(4..=5), true) => SettleKind::AirborneMedium,
        (_, true) => SettleKind::AirborneSmall,
    }
}

/// The words a face prints, as the card store gives them, which Vellum's drawn frame sets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintedText {
    /// The mana cost in `{...}` notation, such as `{1}{U}{U}`.
    pub mana_cost: Option<String>,
    pub type_line: String,
    /// The rules text, one ability to a line, with symbols in `{...}` notation.
    pub rules: Option<String>,
    pub power: Option<String>,
    pub toughness: Option<String>,
    pub loyalty: Option<String>,
    /// The face is a token's, which the frame draws in pewter where a card's is black.
    pub token: bool,
}

/// The [`Plate::rules_size`] of an ability on the stack, whose words are often long.
pub(crate) const STACK_RULES_SIZE: u8 = 74;

/// The [`Plate::rules_size`] of an answer in a chooser. It is one short sentence, on a face as
/// narrow as 102 points on a phone, where the stack's size is too small to read.
pub(crate) const ANSWER_RULES_SIZE: u8 = 105;

/// One ability of a face, said on a plate over the face's lower half, as an ability on the
/// stack shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plate {
    /// The face whose picture the plate covers.
    pub source: FaceId,
    /// A triggered ability rather than an activated one, which the plate's label says.
    pub triggered: bool,
    /// Whether this plate is read inside an ability choice button.
    pub choice: bool,
    /// Whether the picture is the scroll that shows a Saga while one of its chapter abilities is
    /// on the stack: its art on parchment, with no plate.
    pub scroll: bool,
    /// The size its words start at before they shrink to fit, in hundredths of an em, a twelfth of
    /// the face's width.
    pub rules_size: u8,
    /// The paragraph of the source's rules text that says the ability.
    pub rules: String,
    /// The ability's own title, drawn in place of the source's name.
    pub title: Option<String>,
    /// The number drawn on a disc over the picture: the speed that speed's ability raises its
    /// player's to.
    pub numeral: Option<u8>,
}

/// Every face of a match, in [`FaceId`] order: the card back, then each card's faces, then
/// each token's, then a plate face for each ability paragraph of those faces' rules text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FaceList {
    faces: Vec<ListedFace>,
    /// Each face by every name it shows, with the name's hash (`name_hash`), sorted by hash and
    /// then by name. Every card drawn looks its face up here on every frame, and comparing one
    /// hash at each step of the search costs a fraction of comparing names along a tree's path.
    by_name: Vec<(u64, String, FaceId)>,
    by_image: BTreeMap<(String, String), FaceId>,
    /// The plate face of each ability, by its source's face, whether it is triggered, and how
    /// many paragraphs of that kind come before it (`StackItem::Ability`'s `nth`).
    plates: BTreeMap<(FaceId, bool, u8), FaceId>,
    choice_plates: BTreeMap<(FaceId, u8), FaceId>,
    /// The mode chooser's plate of a card's plot, foretell or suspend, by its source's face.
    action_plates: BTreeMap<FaceId, FaceId>,
    /// The scroll of each Saga whose chapter ability has been on the stack, by its source's face.
    scrolls: Vec<(FaceId, FaceId)>,
    /// Each card's faces in its record's order, by the card's name and the name it was asked
    /// for.
    cards: BTreeMap<String, Vec<FaceId>>,
    /// Each card's mana value (`mana_value`), by the card's name and the name it was asked
    /// for. It is worked out from the card's record, because the halves of a split card share
    /// one scan and so one listed face.
    mana_values: BTreeMap<String, u32>,
    /// Each card's printed rarity (`common`, `uncommon`, `rare`, `mythic`, etc.), by the card's
    /// name and the name it was asked for.
    rarities: BTreeMap<String, String>,
    /// The face of each printing that an object's `printing` can name. Printing faces are
    /// found only by this map, never by name: a card's name still finds its ordinary face.
    printings: BTreeMap<PrintingIx, FaceId>,
    /// Faces registered during play for objects whose text or type line was changed.
    changed_faces: Vec<ChangedFace>,
    /// The faces that stand for a card that is face down.
    face_down: Vec<face_down::FaceDown>,
    /// By the face of an Adventure or Omen card with one of its halves active, the face that
    /// shows that half alone in the chooser of ways to cast the card.
    halves: BTreeMap<FaceId, FaceId>,
    /// The faces of the halves of each Room, each with the face of the whole card.
    wholes: Vec<(FaceId, FaceId)>,
    /// The back face of each front face that can transform, by the front face.
    transforming: BTreeMap<FaceId, FaceId>,
    /// Plate faces registered during play for abilities whose text differs from printed.
    custom_plates: Vec<CustomPlate>,
    /// The level bars, by their source's face and `nth`, whose plates already say their
    /// whole level section (`ObjectView::class_bars`).
    class_sections: Vec<(FaceId, u8)>,
    /// Each dungeon face's rooms, where they are on its scan (`room_area`).
    rooms: Vec<(FaceId, Vec<vellum_protocol::card_records::RoomArea>)>,
}

impl FaceList {
    /// The faces of the cards and tokens in `records`. A card's first face is also found by the
    /// card's name and by the name it was asked for.
    #[must_use]
    pub fn from_records(records: &CardRecords) -> Self {
        let mut list = Self::default();
        list.add(
            &records.card_back,
            Vec::new(),
            &[],
            None,
            PrintedText::default(),
        );
        list.extend_records(records);
        list
    }

    /// Lists the first face of `entry` as the picture of printing `ix`. Its name only labels
    /// the placeholder, so it is not registered for lookup by name.
    pub(super) fn add_printing(&mut self, ix: PrintingIx, entry: &CardEntry) -> Option<FaceId> {
        let face = entry.faces.first()?;
        let (printed, text) = printed_text(face, false);
        let id = self.add(&face.images.large, Vec::new(), &face.colors, printed, text);
        self.faces[usize::from(id.0)].names.push(entry.name.clone());
        if self.faces[usize::from(id.0)].adventure.is_none() {
            self.faces[usize::from(id.0)].adventure =
                entry_adventure(entry, false, AdventureBox::Permanent);
        }
        self.printings.insert(ix, id);
        Some(id)
    }

    /// The face of printing `ix`, if the match lists it. Allocates nothing.
    #[must_use]
    pub fn printing(&self, ix: PrintingIx) -> Option<FaceId> {
        self.printings.get(&ix).copied()
    }

    /// The faces of the cards `view` shows at full frame rather than battlefield frame: the
    /// spells and abilities on the stack, top first, then the face-up cards in the hands, after
    /// the card back when there are any. Each face is listed once, and at most [`READ_WHOLE`]
    /// besides the card back are. The client asks for them at full size (`Faces::want_full`),
    /// so that these cards show their cost, type line and rules text. Allocates nothing: the
    /// client lists them whenever it rebuilds its screen.
    #[must_use]
    pub fn read_whole(&self, view: &PlayerView) -> ReadWhole {
        let mut faces = ReadWhole {
            faces: [CARD_BACK; READ_WHOLE + 1],
            len: 1,
        };
        let mut add = |face: Option<FaceId>| {
            if let Some(face) = face
                && faces.len <= READ_WHOLE
                && !faces.faces().contains(&face)
            {
                faces.faces[faces.len] = face;
                faces.len += 1;
            }
        };
        for item in view.stack_with_resolving().rev() {
            match item {
                StackItem::Spell { slot, .. } => {
                    let object = view.objects.iter().find(|object| object.slot == *slot);
                    add(object.and_then(|object| self.find_object_in_view(object, view)));
                }
                StackItem::Ability {
                    name,
                    triggered,
                    nth,
                    text,
                    chapters,
                    speed,
                    ..
                } => {
                    let printing = view.ability_printing(item);
                    let said = (text.as_deref(), *speed);
                    add(self.ability_face(name, printing, *triggered, *nth, said));
                    if chapters.is_some() {
                        add(self.scroll(name, printing));
                    }
                }
            }
        }
        for object in (view.objects.iter()).filter(|o| o.zone == ZoneName::Hand || in_hand_fan(o)) {
            add(self.find_object(object));
        }
        // A card drawn from the full-size array takes its back from there too, so the card
        // back leads the list when there are any others.
        if faces.len == 1 {
            faces.len = 0;
        }
        faces
    }

    /// The face that shows `object`, from its printing first, then its token printing, which
    /// tells apart tokens that share a name, and then from its name. A face-down spell, and a
    /// face-down permanent whose card the viewer may not look at, has the face of a face-down card.
    /// `None` for another card whose name the viewer does not know. When a text-changing effect has altered `object`'s text or type line and
    /// [`Self::sync_view`] has registered a frame face for it, returns that face.
    #[must_use]
    pub fn find_object(&self, object: &ObjectView) -> Option<FaceId> {
        self.find_object_with_x(object, None)
    }

    /// The face of the card behind `object`, which its controller may look at while it is face
    /// down, even as a spell on the stack.
    #[must_use]
    pub fn find_printed_object(&self, object: &ObjectView) -> Option<FaceId> {
        (object.printing.and_then(|ix| self.printing(ix)))
            .or_else(|| (object.token_printing.as_deref()).and_then(|printing| self.find(printing)))
            .or_else(|| self.find_in(object.zone, object.printed_name()?))
    }

    /// The faces, in [`FaceId`] order.
    #[must_use]
    pub fn faces(&self) -> &[ListedFace] {
        &self.faces
    }

    /// Each face ready at board size in the layer numbered as its [`FaceId`], as `vellum_assets`
    /// lays them out: what a host whose asset workers have every face ready gives the client.
    pub fn all_ready(&self) -> impl Iterator<Item = AssetReady> + '_ {
        (0..self.faces.len()).map(|at| {
            let face = FaceId(u16::try_from(at).expect("a match has under 2^16 faces"));
            AssetReady::Face {
                face,
                size: FaceSize::Board,
                layer: face.0,
            }
        })
    }

    /// The face with this id.
    #[must_use]
    pub fn get(&self, face: FaceId) -> Option<&ListedFace> {
        self.faces.get(usize::from(face.0))
    }

    /// The face that shows the card or face named `name`. Allocates nothing.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<FaceId> {
        let hash = name_hash(name);
        let at = self
            .by_name
            .binary_search_by(|(other_hash, other, _)| {
                (*other_hash, other.as_str()).cmp(&(hash, name))
            })
            .ok()?;
        Some(self.by_name[at].2)
    }

    /// The face of the card named `card` that is its `index`th, counting from 0 in its
    /// record's order: the face a spell is cast with (`Candidate::Cast`'s `face`). Allocates
    /// nothing.
    #[must_use]
    pub fn face_of(&self, card: &str, index: u8) -> Option<FaceId> {
        self.cards.get(card)?.get(usize::from(index)).copied()
    }

    /// The mana value of the card named `card` outside the stack, worked out from its printed
    /// cost: a split card adds up both halves' costs and any other card counts its first face's.
    /// X counts as 0, a hybrid symbol with a number as that number, and any other symbol as 1.
    /// `None` for a card not in the match.
    #[must_use]
    pub fn mana_value(&self, card: &str) -> Option<u32> {
        self.mana_values.get(card).copied()
    }

    /// The printed rarity of the card named `card` (for example `"mythic"`), if known.
    /// Allocates nothing.
    #[must_use]
    pub fn rarity(&self, card: &str) -> Option<&str> {
        self.rarities.get(card).map(String::as_str)
    }

    /// Whether the card named `card` is a mythic rare. Allocates nothing.
    #[must_use]
    pub fn is_mythic(&self, card: &str) -> bool {
        self.rarity(card) == Some("mythic")
    }

    /// The type line of the first face of the card named `card`, if it is in the match.
    #[must_use]
    pub fn type_line(&self, card: &str) -> Option<&str> {
        let face = self.cards.get(card)?.first()?;
        Some(&self.faces[usize::from(face.0)].text.type_line)
    }

    /// The face the card named `card` is played with as a land: its first face whose type
    /// line says Land ([CR 712.9]):
    /// "A player playing a modal double-faced card or a copy of a modal double-faced card as a
    /// land chooses one of its faces that’s a land before putting it onto the battlefield."
    /// Allocates nothing.
    ///
    /// [CR 712.9]: https://yawgatog.com/resources/magic-rules/#R7129
    #[must_use]
    pub fn land_face(&self, card: &str) -> Option<FaceId> {
        (self.cards.get(card)?.iter().copied()).find(|&face| {
            (self.faces[usize::from(face.0)].text.type_line)
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word == "Land")
        })
    }

    pub(super) fn add_entry(&mut self, asked: &str, entry: &CardEntry, token: bool) {
        let counted = if entry.layout == "split" {
            entry.faces.len()
        } else {
            entry.faces.len().min(1)
        };
        let mana_value = (entry.faces[..counted].iter())
            .map(|face| cost_value(face.mana_cost.as_deref().unwrap_or("")))
            .sum();
        for name in [asked, entry.name.as_str()] {
            self.mana_values
                .entry(name.to_owned())
                .or_insert(mana_value);
            if !entry.rarity.is_empty() {
                self.rarities
                    .entry(name.to_owned())
                    .or_insert_with(|| entry.rarity.clone());
            }
        }
        if entry.layout == "adventure" && entry.faces.len() >= 2 {
            self.add_adventure_entry(asked, entry, token);
            return;
        }
        if !token && doors::is_room(entry) {
            self.add_room_entry(asked, entry);
            return;
        }
        let mut ids = Vec::with_capacity(entry.faces.len());
        let asked_face_name = if token {
            asked
                .strip_prefix("token:")
                .and_then(|rest| rest.rsplit_once(':'))
                .map_or(asked, |(name, _)| name)
        } else {
            asked
        };
        let asked_face = entry
            .faces
            .iter()
            .position(|face| face.name == asked_face_name)
            .unwrap_or(0);
        let shared_scan = entry.layout == "split";
        for (i, face) in entry.faces.iter().enumerate() {
            let mut names = vec![face.name.clone()];
            if i == 0 {
                names.push(entry.name.clone());
            }
            if i == asked_face {
                names.push(asked.to_owned());
            }
            let (printed, text) = printed_text(face, token);
            ids.push(self.add_face(
                &face.images.large,
                shared_scan,
                names,
                &face.colors,
                printed,
                text,
            ));
            self.add_rooms(ids[i], &face.rooms);
        }
        self.add_transform(entry, &ids);
        if !token {
            for name in [asked, entry.name.as_str()] {
                self.cards
                    .entry(name.to_owned())
                    .or_insert_with(|| ids.clone());
            }
        }
    }

    /// Adds a sample for the component gallery. Its image key has no Scryfall scan, so the
    /// asset worker draws the frame from the supplied text and colors.
    pub fn add_preview(&mut self, name: &str, colors: &str, text: PrintedText) {
        self.add(
            &format!("gallery/{name}"),
            vec![name.to_owned()],
            &colors
                .chars()
                .map(|color| color.to_string())
                .collect::<Vec<_>>(),
            None,
            text,
        );
    }

    /// Adds the face showing `image`, or adds `names` to the face already listed with it. A
    /// name already listed keeps its first face.
    fn add(
        &mut self,
        image: &str,
        names: Vec<String>,
        colors: &[String],
        printed: Option<[i32; 2]>,
        text: PrintedText,
    ) -> FaceId {
        self.add_face(image, false, names, colors, printed, text)
    }

    /// Like [`Self::add`], sharing one face across entries with the same image only when
    /// `shared_scan` is set (split cards) or both faces have the same name (duplicate records).
    /// Flip tokens such as `Wicked // Cursed` share a scan URL across distinct faces and must
    /// keep separate [`ListedFace`] entries so each Role displays its own name and rules text.
    fn add_face(
        &mut self,
        image: &str,
        shared_scan: bool,
        names: Vec<String>,
        colors: &[String],
        printed: Option<[i32; 2]>,
        text: PrintedText,
    ) -> FaceId {
        let next = FaceId(u16::try_from(self.faces.len()).expect("a match has under 2^16 faces"));
        let key = (
            image.to_owned(),
            if shared_scan {
                String::new()
            } else {
                names.first().cloned().unwrap_or_default()
            },
        );
        let id = *self.by_image.entry(key).or_insert(next);
        if id == next {
            self.faces.push(ListedFace {
                image: image.to_owned(),
                names: Vec::new(),
                colors: colors.to_vec(),
                printed,
                text,
                plate: None,
                printed_cost: None,
                printed_type_line: None,
                title: None,
                mode: None,
                declared_x: None,
                adventure: None,
                half: false,
                room: None,
            });
        }
        for name in names {
            self.name_face(&name, id);
            let listed = &mut self.faces[usize::from(id.0)];
            if !listed.names.contains(&name) {
                listed.names.push(name);
            }
        }
        id
    }

    /// Lets `name` find `id`, if it finds no face yet.
    fn name_face(&mut self, name: &str, id: FaceId) {
        let hash = name_hash(name);
        let search = self.by_name.binary_search_by(|(other_hash, other, _)| {
            (*other_hash, other.as_str()).cmp(&(hash, name))
        });
        if let Err(at) = search {
            self.by_name.insert(at, (hash, name.to_owned(), id));
        }
    }
}

/// The printed power and toughness of `face`, when both are numbers, and the words its drawn
/// frame prints.
fn printed_text(face: &CardFace, token: bool) -> (Option<[i32; 2]>, PrintedText) {
    let printed = (face.power.as_deref())
        .zip(face.toughness.as_deref())
        .and_then(|(power, toughness)| Some([power.parse().ok()?, toughness.parse().ok()?]));
    let text = PrintedText {
        mana_cost: face.mana_cost.clone(),
        type_line: face.type_line.clone(),
        rules: face.oracle_text.clone(),
        power: face.power.clone(),
        toughness: face.toughness.clone(),
        loyalty: face.loyalty.clone(),
        token,
    };
    (printed, text)
}

/// Whether `paragraph` of a face's rules text supplies a triggered or activated ability plate.
#[must_use]
pub fn says_ability(paragraph: &str, triggered: bool) -> bool {
    if triggered {
        is_triggered_ability_paragraph(paragraph)
    } else {
        is_activated_ability_paragraph(paragraph)
    }
}

/// The client's faces: the match's list, and the layer each face has landed in at each size.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Faces {
    list: FaceList,
    /// By [`FaceId`]: the face's layer in the board-size array, once it has one.
    board: Vec<Option<u16>>,
    /// By [`FaceId`]: the face's layer in the full-size array, once it has one.
    full: Vec<Option<u16>>,
    /// The faces asked for at full size (`want_full`) that the host has not been told of yet.
    wanted: Vec<FaceId>,
    /// By [`FaceId`]: whether the face has been asked for at full size since it last lost its
    /// full-size layer, so that it is asked for once.
    asked: Vec<bool>,
    /// The faces the screen last showed at full size (`show_full`): the hands', the stack's and
    /// a prompt's. The host's asset workers reuse another full-size layer before one of these.
    shown_full: Vec<FaceId>,
    /// How many lists came before this one (`replace`), so that a host can tell a new list from
    /// an equal one given again, whose faces have no layers again either.
    number: u64,
    /// Since when, and for how long, board-size faces are turned away (`hold_scans`), both in
    /// nanoseconds since the client started.
    held: Option<(u64, u64)>,
}

impl Faces {
    /// A new match's faces, none of which has a layer yet.
    #[must_use]
    pub fn new(list: FaceList) -> Self {
        let count = list.faces.len();
        Self {
            list,
            board: vec![None; count],
            full: vec![None; count],
            // Room for what the hands and the stack ask for at once (`FaceList::read_whole`)
            // and a few more, so that asking for them while a match plays allocates nothing.
            wanted: Vec::with_capacity(2 * (READ_WHOLE + 1)),
            asked: vec![false; count],
            shown_full: Vec::with_capacity(2 * (READ_WHOLE + 1)),
            number: 0,
            held: None,
        }
    }

    /// Replaces the list with a new match's, none of whose faces has a layer yet, and numbers
    /// it one more than the list it replaces.
    pub fn replace(&mut self, list: FaceList) {
        let number = self.number + 1;
        *self = Self {
            number,
            ..Self::new(list)
        };
    }

    /// How many lists came before this one. A host makes its face arrays again whenever it
    /// changes, even for a list equal to the last. Faces added during play (`sync_view`) keep
    /// the number: the list only grows, and the host prepares the faces past those it has.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.number
    }

    #[must_use]
    pub fn list(&self) -> &FaceList {
        &self.list
    }

    /// Records that `face` has landed in `layer` of the array for `size`. A face the list does
    /// not hold, from a match that has since been replaced, is ignored. The full-size array
    /// holds few layers and reuses the least recently asked-for one, so a full-size face that
    /// held `layer` before has lost it, and is drawn at board size until it is asked for again.
    pub fn arrived(&mut self, face: FaceId, size: FaceSize, layer: u16) {
        if size == FaceSize::Full && usize::from(face.0) < self.full.len() {
            for (held, asked) in self.full.iter_mut().zip(&mut self.asked) {
                if *held == Some(layer) {
                    *held = None;
                    *asked = false;
                }
            }
        }
        let layers = match size {
            FaceSize::Board => &mut self.board,
            FaceSize::Full => &mut self.full,
        };
        if let Some(slot) = layers.get_mut(usize::from(face.0)) {
            *slot = Some(layer);
        }
    }

    /// Forgets every face's full-size layer, because the renderer freed the full-size array when
    /// memory ran low (docs/vellum-3d.md, "Hosts": "Low memory"). Those faces draw from their
    /// board-size layers until a full-size layer arrives again. Board-size layers are kept.
    pub fn low_memory(&mut self) {
        self.full.fill(None);
        self.asked.fill(false);
    }

    /// Records `faces` as the ones the screen shows at full size now, in place of those it
    /// showed before, and asks for each (`want_full`). The client calls it whenever it
    /// rebuilds its screen.
    pub fn show_full(&mut self, faces: impl IntoIterator<Item = FaceId>) {
        self.shown_full.clear();
        for face in faces {
            if !self.shown_full.contains(&face) {
                self.shown_full.push(face);
            }
            self.want_full(face);
        }
    }

    /// The faces the screen last showed at full size (`show_full`).
    #[must_use]
    pub fn shown_full(&self) -> &[FaceId] {
        &self.shown_full
    }

    /// Asks for `face` at full size, because a card is being read (docs/vellum-3d.md, "Sizes
    /// and memory"). A face that has a full-size layer, or has been asked for already, is not
    /// asked for again. Until its full-size layer arrives it is drawn from its board-size one.
    pub fn want_full(&mut self, face: FaceId) {
        let at = usize::from(face.0);
        if self.full_layer_of(face).is_some() || self.asked.get(at).is_none_or(|&asked| asked) {
            return;
        }
        self.asked[at] = true;
        self.wanted.push(face);
    }

    /// The faces asked for at full size since the last call, each once, for the host to hand
    /// its asset workers.
    pub fn drain_wanted(&mut self) -> impl Iterator<Item = FaceId> + '_ {
        self.wanted.drain(..)
    }

    /// The face that shows the card or face named `name`. Allocates nothing.
    #[must_use]
    pub fn face(&self, name: &str) -> Option<&ListedFace> {
        self.list.get(self.list.find(name)?)
    }

    /// The mana value of the card named `name`, if known. Allocates nothing.
    #[must_use]
    pub fn mana_value(&self, name: &str) -> Option<u32> {
        self.list.mana_value(name)
    }

    /// The printed rarity of the card named `name`, if known. Allocates nothing.
    #[must_use]
    pub fn rarity(&self, name: &str) -> Option<&str> {
        self.list.rarity(name)
    }

    /// Whether the card named `name` is a mythic rare. Allocates nothing.
    #[must_use]
    pub fn is_mythic(&self, name: &str) -> bool {
        self.list.is_mythic(name)
    }

    /// The listed face of the printing `ix` and its board-size layer, if resident.
    pub fn listed_board_printing(&self, ix: PrintingIx) -> (Option<&ListedFace>, Option<u16>) {
        self.listed_board_at(self.list.printing(ix))
    }

    /// The listed face and board-size layer that draw `shown`. A changed cost, type line,
    /// choice of modes or declared X uses its changed face once that layer is ready.
    pub fn listed_board_of(
        &self,
        shown: &ObjectView,
        name: &str,
    ) -> (Option<&ListedFace>, Option<u16>) {
        self.listed_board_of_with_x(shown, name, None)
    }

    /// The listed face and its board-size layer, if resident, from one name lookup.
    pub fn listed_board(&self, name: &str) -> (Option<&ListedFace>, Option<u16>) {
        self.listed_board_at(self.list.find(name))
    }

    pub(super) fn listed_board_at(&self, id: Option<FaceId>) -> (Option<&ListedFace>, Option<u16>) {
        id.map_or((None, None), |id| {
            (self.list.get(id), self.board_layer_of(id))
        })
    }

    /// The board-size layer of the face that shows the card or face named `name`, once it has
    /// one. Allocates nothing.
    #[must_use]
    pub fn board_layer(&self, name: &str) -> Option<u16> {
        self.board_layer_of(self.list.find(name)?)
    }

    /// The board-size layer of the face that shows printing `ix`, once it has one.
    #[must_use]
    pub fn printing_layer(&self, ix: PrintingIx) -> Option<u16> {
        self.board_layer_of(self.list.printing(ix)?)
    }

    /// The board-size layer of `face`, once it has one.
    #[must_use]
    pub fn board_layer_of(&self, face: FaceId) -> Option<u16> {
        self.board.get(usize::from(face.0)).copied().flatten()
    }

    /// The full-size layer of `face`, once it has one.
    #[must_use]
    pub fn full_layer_of(&self, face: FaceId) -> Option<u16> {
        self.full.get(usize::from(face.0)).copied().flatten()
    }

    /// The full-size layers of `face` and of the card back, once both have them: a card drawn
    /// from the full-size array takes its back from that array too.
    #[must_use]
    pub fn full_layers(&self, face: Option<FaceId>) -> Option<[u16; 2]> {
        Some([self.full_layer_of(face?)?, self.full_layer_of(CARD_BACK)?])
    }

    /// The full-size layers of the face that shows `object` (`FaceList::find_object`) and of
    /// the card back, once both have them.
    #[must_use]
    pub fn full_layers_of_object(&self, object: &ObjectView) -> Option<[u16; 2]> {
        self.full_layers_of_object_with_x(object, None)
    }
}
