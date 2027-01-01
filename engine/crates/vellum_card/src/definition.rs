//! A card and its faces: the characteristics printed on each, and how a stack entry or a
//! decision names one of a face's abilities.

mod bestow;
mod cast_zone;
mod converted;
mod counted_discard;
mod face;
mod face_ability;
mod face_builders;
mod face_down;
mod flavor_word;
mod loyalty;
mod prevented;
mod room;
mod set_code;
mod wording;
pub use bestow::BESTOW_ENCHANT;
pub use face::{Face, FaceUse};
pub use face_ability::{FaceAbility, ObjectAbility};
pub use face_down::{
    FACE_DOWN, FACE_DOWN_ARTIFACT_5_5, FACE_DOWN_LANDS, FACE_DOWN_SPECS, FACE_DOWN_TYPED,
    FACE_DOWN_TYPED_WAYS, FACE_DOWN_WARD, FaceDownSpecIx, is_face_down_face,
};
pub use flavor_word::{FlavorWord, WordPlace};
pub use room::{Door, Halves, doors, halves, room};
pub use set_code::SetCode;
pub use wording::{Join, Reference, ReferenceNoun, Wording};

/// How a card's printed characteristics are divided. Sagas, Classes, Cases and levelers
/// have one face with abilities that depend on counters or designations. A prototype card is
/// a single face whose definition also supplies its prototyped characteristics
/// ([`Face::prototyped`]). Those differences belong in the card vocabulary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Single,
    Transforming,
    /// A modal double-faced card: either face can be cast or, as a land, played
    /// ([CR 712.8b]): "A player casting a modal double-faced card or a copy of a modal
    /// double-faced card as a spell chooses which face they are casting before putting it onto
    /// the stack." Only that face says whether it may be cast ([`Shape::can_cast_back`]). Each
    /// face has its own mana cost and mana value, and off the stack and the battlefield the
    /// card has only its front face's characteristics. An effect can transform the permanent.
    ///
    /// [CR 712.8b]: https://yawgatog.com/resources/magic-rules/#R7128b
    Modal,
    Split {
        fuse: bool,
    },
    /// A Room, a split permanent card whose halves share one type line ([CR 709.5]): "A shared
    /// type line on such an object represents two static abilities that function on the
    /// battlefield. These are “As long as this permanent doesn’t have the ‘left half unlocked’
    /// designation, it doesn’t have the name, mana cost, or rules text of this object’s left
    /// half”", and the same of the right half. The two halves are cast, and are combined in
    /// every zone but the stack and the battlefield, as those of any split card.
    ///
    /// The definition has four faces, and which one a permanent has up says which of its
    /// halves, its doors ([CR 709.5j]), are unlocked: [`FaceIx::FRONT`] the left one,
    /// [`FaceIx::BACK`] the right one, [`FaceIx::FUSED`] both and [`FaceIx::LOCKED`] neither.
    /// [`doors`] makes the last two of the halves.
    ///
    /// [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095
    /// [CR 709.5j]: https://yawgatog.com/resources/magic-rules/#R7095j
    Room,
    /// An adventurer card. Its resolving Adventure exiles it, and that permission lets its
    /// controller cast the normal face when they could normally cast a spell of its type
    /// ([CR 716.3d]).
    ///
    /// [CR 716.3d]: https://yawgatog.com/resources/magic-rules/#R7163d
    Adventure,
    /// An omen card, which its controller shuffles into its owner's library as it resolves as an
    /// Omen ([CR 721.3d]). A player casts it normally or as an Omen, and for the latter "only the
    /// alternative characteristics are evaluated to see if it can be cast" ([CR 721.3a]).
    /// Everywhere else it is its front face ([CR 721.4]): "In every zone except the stack, and
    /// while on the stack not as an Omen, an omen card has only its normal characteristics."
    ///
    /// [CR 721.3a]: https://yawgatog.com/resources/magic-rules/#R7213a
    /// [CR 721.3d]: https://yawgatog.com/resources/magic-rules/#R7213d
    /// [CR 721.4]: https://yawgatog.com/resources/magic-rules/#R7214
    Omen,
    Prepared,
    Flip,
    /// One card of a meld pair ([CR 713.1]), with one front face: `with` names the other
    /// card of the pair and `into` the combined back face they meld into, each a separate
    /// card definition.
    ///
    /// [CR 713.1]: https://yawgatog.com/resources/magic-rules/#R7131
    Meld {
        with: &'static str,
        into: &'static str,
    },
    /// The combined back face of a meld pair, with one face: only the characteristics of the
    /// permanent two melded cards become ([CR 713.1b]): "The back faces of a meld pair are used
    /// only to determine the characteristics of the melded permanent that pair becomes on the
    /// battlefield." It is never a card in a deck, and its face can't be cast or played.
    ///
    /// [CR 713.1b]: https://yawgatog.com/resources/magic-rules/#R7131b
    Melded,
    /// The rules of a designation a player can have, as one face of triggered abilities
    /// ([`crate::PlayerDesignation`]). It is never a card in a deck or in any zone: its
    /// abilities have no source and are controlled by the designation's holder (see
    /// [CR 726.2]): "These triggered abilities have no source and are controlled by the
    /// player who was the monarch at the time the abilities triggered."
    ///
    /// [CR 726.2]: https://yawgatog.com/resources/magic-rules/#R7262
    Designation(crate::PlayerDesignation),
    /// The rules of an inherent triggered ability a player has, as one face of abilities that
    /// only rules code makes trigger: the ability of speed ([CR 702.179d]): "This ability has no
    /// source and is controlled by that player." It is never a card in a deck or in any zone.
    ///
    /// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
    Inherent,
}

impl Shape {
    /// The number of printed faces or sets of alternative characteristics in the definition.
    pub const fn face_count(self) -> usize {
        match self {
            Self::Single
            | Self::Meld { .. }
            | Self::Melded
            | Self::Designation(_)
            | Self::Inherent => 1,
            Self::Transforming
            | Self::Modal
            | Self::Split { .. }
            | Self::Room
            | Self::Adventure
            | Self::Omen
            | Self::Prepared
            | Self::Flip => 2,
        }
    }

    /// Whether the definition includes a combined spell for the fuse ability.
    pub const fn has_fuse(self) -> bool {
        matches!(self, Self::Split { fuse: true })
    }

    /// Whether the card is a split card, with two castable halves on one face ([CR 709.2]):
    /// "Although split cards have two castable halves, each split card is only one card."
    ///
    /// [CR 709.2]: https://yawgatog.com/resources/magic-rules/#R7092
    #[inline]
    pub const fn is_split(self) -> bool {
        matches!(self, Self::Split { .. } | Self::Room)
    }

    /// The number of sets of characteristics: the printed ones, the fused spell if present, and
    /// for a Room those with both doors unlocked and with neither.
    pub const fn characteristics_count(self) -> usize {
        let made = if matches!(self, Self::Room) {
            2
        } else {
            self.has_fuse() as usize
        };
        self.face_count() + made
    }

    /// Whether the card itself is double-faced, with a different face printed on each side.
    pub const fn is_double_faced(self) -> bool {
        matches!(self, Self::Transforming | Self::Modal)
    }

    /// Whether the second face is normally available as a spell. A player chooses a modal
    /// face ([CR 712.8b]), a split half ([CR 709.3]), an Adventure ([CR 716.3]) or an
    /// Omen ([CR 721.3]). Only copies can use a prepare spell's inset characteristics
    /// ([CR 723.3]).
    ///
    /// [CR 712.8b]: https://yawgatog.com/resources/magic-rules/#R7128b
    /// [CR 709.3]: https://yawgatog.com/resources/magic-rules/#R7093
    /// [CR 716.3]: https://yawgatog.com/resources/magic-rules/#R7163
    /// [CR 721.3]: https://yawgatog.com/resources/magic-rules/#R7213
    /// [CR 723.3]: https://yawgatog.com/resources/magic-rules/#R7233
    pub const fn can_cast_back(self) -> bool {
        matches!(
            self,
            Self::Modal | Self::Split { .. } | Self::Room | Self::Adventure | Self::Omen
        )
    }

    /// Of one card of a meld pair, the name of the other card and of the combined back face
    /// they meld into.
    pub const fn meld_pair(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Meld { with, into } => Some((with, into)),
            Self::Single
            | Self::Transforming
            | Self::Modal
            | Self::Split { .. }
            | Self::Room
            | Self::Adventure
            | Self::Omen
            | Self::Prepared
            | Self::Flip
            | Self::Melded
            | Self::Designation(_)
            | Self::Inherent => None,
        }
    }
}

/// One card: its name and its faces.
#[derive(Debug)]
pub struct CardDef {
    pub name: &'static str,
    pub shape: Shape,
    /// The printed faces, front first, followed by the combined spell for a card with fuse
    /// and by the permanent with both doors unlocked and with neither for a Room.
    pub faces: &'static [Face],
    /// The tokens and emblems this card can create, so a game's table holds them.
    pub tokens: &'static [&'static CardDef],
}

impl CardDef {
    /// The face a card has in every zone but the battlefield and the stack, where it may have
    /// another one up.
    pub fn front(&self) -> &'static Face {
        self.face(FaceIx::FRONT)
    }

    /// The face at `face`, or for [`FaceIx::DOWN`] the characteristics every face-down
    /// permanent has, [`FACE_DOWN`], and for [`FaceIx::DOWN_WARD`] those of a cloaked or
    /// disguised one, [`FACE_DOWN_WARD`]. [`FaceIx::DOWN_ARTIFACT_5_5`] has
    /// [`FACE_DOWN_ARTIFACT_5_5`]'s.
    #[inline]
    pub fn face(&self, face: FaceIx) -> &'static Face {
        if face.is_face_down() {
            return face_down(face);
        }
        &self.faces[usize::from(face.0)]
    }

    /// Each set of characteristics the definition provides, starting with its printed faces.
    pub fn face_ixs(&self) -> impl Iterator<Item = FaceIx> {
        crate::OneAtATime(
            (0..self.faces.len()).map(|i| FaceIx(u8::try_from(i).expect("a few faces"))),
        )
    }

    /// The indices of the printed faces.
    pub fn printed_face_ixs(&self) -> impl Iterator<Item = FaceIx> {
        self.face_ixs().take(self.shape.face_count())
    }

    /// The name of the other printed face when one is up.
    pub fn other_face_name(&self, up: FaceIx) -> Option<&'static str> {
        if self.shape.face_count() != 2 {
            return None;
        }
        match up {
            FaceIx::FRONT => Some(self.face_name(FaceIx::BACK)),
            FaceIx::BACK => Some(self.face_name(FaceIx::FRONT)),
            _ => None,
        }
    }

    /// The name of the face at `face`, the name a spell or permanent with that face up has
    /// ([CR 712.6e](https://yawgatog.com/resources/magic-rules/#R7126e)): "While a modal
    /// double-faced spell is on the stack or a modal double-faced permanent is on the
    /// battlefield, it has only the characteristics of the face that's up." The same holds of
    /// a nonmodal one ([CR 712.6d](https://yawgatog.com/resources/magic-rules/#R7126d)):
    /// "While a nonmodal double-faced permanent has its back face up, it has only the
    /// characteristics of its back face." A face-down permanent has no name (CR 708.2a): the
    /// empty string.
    pub fn face_name(&self, face: FaceIx) -> &'static str {
        if face == FaceIx::FRONT
            && (!(self.shape.is_split() || matches!(self.shape, Shape::Prepared))
                || self.front().name.is_empty())
        {
            self.name
        } else {
            self.face(face).name
        }
    }
}

/// The characteristics of the face-down face `face`, out of line: most games have none.
#[cold]
#[inline(never)]
fn face_down(face: FaceIx) -> &'static Face {
    if face == FaceIx::DOWN_WARD {
        &FACE_DOWN_WARD
    } else if face == FaceIx::DOWN_ARTIFACT_5_5 {
        &FACE_DOWN_ARTIFACT_5_5
    } else if let Some(index) = face.down_land_index() {
        &FACE_DOWN_LANDS[index]
    } else if let Some(index) = face.down_typed_index() {
        &FACE_DOWN_TYPED[index]
    } else if let Some(index) = face.down_spec_index() {
        &FACE_DOWN_SPECS[index]
    } else {
        &FACE_DOWN
    }
}

/// Which of a card's faces: an index into [`CardDef::faces`], read with [`CardDef::face`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FaceIx(u8);

impl FaceIx {
    /// The front face, a card's only face unless it has two.
    pub const FRONT: FaceIx = FaceIx(0);
    /// The back face of a double-faced card.
    pub const BACK: FaceIx = FaceIx(1);
    /// The combined characteristics of a split spell cast with fuse, and of a Room with both
    /// doors unlocked ([`Shape::Room`]).
    pub const FUSED: FaceIx = FaceIx(2);
    /// A Room with neither door unlocked, which has no name, mana cost or abilities
    /// ([`Shape::Room`]).
    pub const LOCKED: FaceIx = FaceIx(3);
    /// The prototyped characteristics of a prototype card, which has one printed face
    /// ([`Face::prototyped`]).
    pub const PROTOTYPE: FaceIx = FaceIx(1);
    /// The bestowed characteristics of a single-faced card with bestow, an Aura with enchant
    /// creature ([`crate::CastingOption::Bestow`]), as [`FaceIx::PROTOTYPE`] is for prototype
    /// ([CR 702.103b](https://yawgatog.com/resources/magic-rules/#R702103b)): "As a spell cast
    /// bestowed is put onto the stack, it becomes an Aura enchantment and gains enchant
    /// creature."
    pub const BESTOWED: FaceIx = FaceIx(1);
    /// Face down: a permanent whose card is turned face down
    /// ([CR 110.5](https://yawgatog.com/resources/magic-rules/#R1105)): "A permanent's status
    /// is its physical state. There are four status categories, each of which has two possible
    /// values: tapped/untapped, flipped/unflipped, face up/face down, and phased in/phased
    /// out." Its characteristics are [`FACE_DOWN`]'s, whichever card it is, so every reader
    /// of [`CardDef::face`] sees what a face-down permanent has.
    pub const DOWN: FaceIx = FaceIx(u8::MAX);
    /// Face down with ward {2}: a cloaked permanent
    /// ([CR 701.58a](https://yawgatog.com/resources/magic-rules/#R70158a)): "To cloak a card,
    /// turn it face down. It becomes a 2/2 face-down creature card with ward {2}, no name, no
    /// subtypes, and no mana cost." A card cast with disguise is the same
    /// ([CR 702.168a](https://yawgatog.com/resources/magic-rules/#R702168a)): "You may cast
    /// this card as a 2/2 face-down creature with ward {2}, no name, no subtypes, and no mana
    /// cost by paying {3} rather than paying its mana cost." Its characteristics are
    /// [`FACE_DOWN_WARD`]'s. Every test of whether a face is down asks
    /// [`FaceIx::is_face_down`], which this face and [`FaceIx::DOWN`] both answer.
    pub const DOWN_WARD: FaceIx = FaceIx(u8::MAX - 1);
    /// Face down as a 5/5 artifact creature: a card put onto the battlefield by
    /// [`crate::FaceDownWay::ArtifactCreature5_5`]. Its characteristics are
    /// [`FACE_DOWN_ARTIFACT_5_5`]'s, and [`FaceIx::is_face_down`] holds of it too.
    pub const DOWN_ARTIFACT_5_5: FaceIx = FaceIx(u8::MAX - 2);
    /// Face down as a Plains land ([`crate::FaceDownEffect::ReturnFaceDownLand`]).
    pub const DOWN_PLAINS: FaceIx = FaceIx(u8::MAX - 3);
    /// Face down as an Island land ([`crate::FaceDownEffect::ReturnFaceDownLand`]).
    pub const DOWN_ISLAND: FaceIx = FaceIx(u8::MAX - 4);
    /// Face down as a Swamp land ([`crate::FaceDownEffect::ReturnFaceDownLand`]).
    pub const DOWN_SWAMP: FaceIx = FaceIx(u8::MAX - 5);
    /// Face down as a Mountain land ([`crate::FaceDownEffect::ReturnFaceDownLand`]).
    pub const DOWN_MOUNTAIN: FaceIx = FaceIx(u8::MAX - 6);
    /// Face down as a Forest land ([`crate::FaceDownEffect::ReturnFaceDownLand`]).
    pub const DOWN_FOREST: FaceIx = FaceIx(u8::MAX - 7);

    /// Face down as a 2/2 Cyberman artifact creature, the first of
    /// [`FACE_DOWN_TYPED`] ([`crate::FaceDownWay::TypedArtifactCreature`]).
    pub const DOWN_CYBERMAN: FaceIx = FaceIx(u8::MAX - 8);
    /// Face down as a 2/2 Horror creature, the second of [`FACE_DOWN_TYPED`]
    /// ([`crate::FaceDownWay::TypedCreature`]).
    pub const DOWN_HORROR: FaceIx = FaceIx(u8::MAX - 9);

    /// Face down as the first of [`FACE_DOWN_SPECS`], a 3/3 creature with two abilities
    /// ([`FaceDownSpecIx::NOTED_NAME_3_3`]).
    pub const DOWN_NOTED_NAME: FaceIx = FaceIx(u8::MAX - 10);

    /// The face of a face-down creature with the characteristics at `spec`.
    pub const fn down_spec(spec: FaceDownSpecIx) -> FaceIx {
        match spec {
            FaceDownSpecIx::NOTED_NAME_3_3 => FaceIx::DOWN_NOTED_NAME,
            _ => panic!("a place in `FACE_DOWN_SPECS`"),
        }
    }

    /// The index into [`FACE_DOWN_SPECS`] and [`FACE_DOWN_SPEC_CARDS`], if this is the face of a
    /// face-down creature with a size and abilities that an effect listed.
    pub const fn down_spec_index(self) -> Option<usize> {
        match self {
            FaceIx::DOWN_NOTED_NAME => Some(0),
            _ => None,
        }
    }

    /// The face of a face-down 2/2 artifact creature of type `subtype`, if
    /// [`FACE_DOWN_TYPED_WAYS`] lists that way.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only the creature types that some card lists have a face-down face"
    )]
    pub const fn down_artifact(subtype: crate::Subtype) -> Option<FaceIx> {
        match subtype {
            crate::Subtype::Cyberman => Some(FaceIx::DOWN_CYBERMAN),
            _ => None,
        }
    }

    /// The face of a face-down 2/2 creature of type `subtype` that is no artifact, if
    /// [`FACE_DOWN_TYPED_WAYS`] lists that way.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only the creature types that some card lists have a face-down face"
    )]
    pub const fn down_creature(subtype: crate::Subtype) -> Option<FaceIx> {
        match subtype {
            crate::Subtype::Horror => Some(FaceIx::DOWN_HORROR),
            _ => None,
        }
    }

    /// The index into [`FACE_DOWN_TYPED`] and [`FACE_DOWN_TYPED_CARDS`], if
    /// this is the face of a face-down creature with a creature type.
    pub const fn down_typed_index(self) -> Option<usize> {
        match self {
            FaceIx::DOWN_CYBERMAN => Some(0),
            FaceIx::DOWN_HORROR => Some(1),
            _ => None,
        }
    }

    /// The face-down land face for basic land `subtype`, if it is one.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only the five basic land subtypes have face-down land faces"
    )]
    pub const fn down_land(subtype: crate::Subtype) -> Option<FaceIx> {
        match subtype {
            crate::Subtype::Plains => Some(FaceIx::DOWN_PLAINS),
            crate::Subtype::Island => Some(FaceIx::DOWN_ISLAND),
            crate::Subtype::Swamp => Some(FaceIx::DOWN_SWAMP),
            crate::Subtype::Mountain => Some(FaceIx::DOWN_MOUNTAIN),
            crate::Subtype::Forest => Some(FaceIx::DOWN_FOREST),
            _ => None,
        }
    }

    /// The index into [`FACE_DOWN_LANDS`] and [`FACE_DOWN_LAND_CARDS`], if this is a face-down
    /// basic land face.
    pub const fn down_land_index(self) -> Option<usize> {
        match self {
            FaceIx::DOWN_PLAINS => Some(0),
            FaceIx::DOWN_ISLAND => Some(1),
            FaceIx::DOWN_SWAMP => Some(2),
            FaceIx::DOWN_MOUNTAIN => Some(3),
            FaceIx::DOWN_FOREST => Some(4),
            _ => None,
        }
    }

    /// The face at `index` of [`CardDef::faces`].
    pub const fn of_index(index: u8) -> FaceIx {
        FaceIx(index)
    }

    /// Whether this is a face-down face: [`FaceIx::DOWN`], [`FaceIx::DOWN_WARD`],
    /// [`FaceIx::DOWN_ARTIFACT_5_5`], a face-down basic land, a face-down creature with a
    /// creature type or one of [`FACE_DOWN_SPECS`], the last of which has the lowest index.
    #[inline]
    pub const fn is_face_down(self) -> bool {
        self.0 >= FaceIx::DOWN_NOTED_NAME.0
    }

    /// The index in [`CardDef::faces`], as wire formats write it.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// The card a token copying a face-down permanent is a copy of: one face, [`FACE_DOWN`], and no
/// name. Face up or face down is a status
/// ([CR 110.5](https://yawgatog.com/resources/magic-rules/#R1105)), which a copy doesn't copy
/// ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)): "Other effects ...,
/// status, counters, and stickers are not copied." What it does copy are the face-down
/// values ([CR 708.2](https://yawgatog.com/resources/magic-rules/#R7082)): "Any listed
/// characteristics are the copiable values of that object's characteristics." So the copy is
/// a face-up token of this card, which every game table holds: public, it betrays nothing of
/// the card behind the original.
pub static FACE_DOWN_COPY: CardDef = CardDef {
    name: "",
    shape: Shape::Single,
    faces: std::slice::from_ref(&FACE_DOWN),
    tokens: &[],
};

/// The card that holds [`FACE_DOWN_WARD`], so a game's table can number its ward ability and
/// index the listener of a permanent whose face is [`FaceIx::DOWN_WARD`]. A table holds it only
/// when some face of the game can be cast with disguise or cloaks a card. It is also
/// [`FACE_DOWN_COPY`]'s twin: a copy of such a permanent is a face-up token of it, whose ward
/// {2} is one of the copiable values the cloak or disguise lists (CR 708.2, quoted at
/// [`FACE_DOWN_COPY`]).
pub static FACE_DOWN_WARD_CARD: CardDef = CardDef {
    name: "",
    shape: Shape::Single,
    faces: std::slice::from_ref(&FACE_DOWN_WARD),
    tokens: &[],
};

/// The card that holds [`FACE_DOWN_ARTIFACT_5_5`]: what a copy of a permanent whose face is
/// [`FaceIx::DOWN_ARTIFACT_5_5`] is a copy of, as [`FACE_DOWN_COPY`] is for a 2/2. A game's table
/// holds it only when a card of the game puts cards onto the battlefield so.
pub static FACE_DOWN_ARTIFACT_5_5_CARD: CardDef = CardDef {
    name: "",
    shape: Shape::Single,
    faces: std::slice::from_ref(&FACE_DOWN_ARTIFACT_5_5),
    tokens: &[],
};

/// The cards that hold [`FACE_DOWN_TYPED`], in the same order: what a copy or
/// last-known-information record of such a permanent uses, as [`FACE_DOWN_COPY`] is for a 2/2. A
/// game's table holds one only when a card of the game makes cards that.
pub static FACE_DOWN_TYPED_CARDS: [CardDef; 2] = [
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_TYPED[0]),
        tokens: &[],
    },
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_TYPED[1]),
        tokens: &[],
    },
];

/// The cards that hold [`FACE_DOWN_SPECS`], in the same order: what a copy or record of such a
/// permanent uses, and where its abilities are found. A game's table holds one only when a card of
/// the game puts cards onto the battlefield so.
pub static FACE_DOWN_SPEC_CARDS: [CardDef; 1] = [CardDef {
    name: "",
    shape: Shape::Single,
    faces: std::slice::from_ref(&FACE_DOWN_SPECS[0]),
    tokens: &[],
}];

/// The cards that hold [`FACE_DOWN_LANDS`], in [`crate::BasicLandTypes::SUBTYPES`] order: what a
/// copy or last-known-information record of a face-down basic land uses, as [`FACE_DOWN_COPY`] is
/// for a 2/2. A game's table holds one only when a card of the game returns cards as that land.
pub static FACE_DOWN_LAND_CARDS: [CardDef; 5] = [
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_LANDS[0]),
        tokens: &[],
    },
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_LANDS[1]),
        tokens: &[],
    },
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_LANDS[2]),
        tokens: &[],
    },
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_LANDS[3]),
        tokens: &[],
    },
    CardDef {
        name: "",
        shape: Shape::Single,
        faces: std::slice::from_ref(&FACE_DOWN_LANDS[4]),
        tokens: &[],
    },
];

/// A card with one face. For a face built by hand, start from [`Face::EMPTY`] and
/// set its cost, types, colors and abilities. Card files such as Counterspell get
/// the printed characteristics from their `Printed` entry and supply the abilities.
///
/// # Panics
///
/// Panics if [`CardDef::check`] rejects the definition. In a `static`, this panic
/// is a compile error.
///
/// [`add_mana`](crate::effect::build::add_mana) is reserved
/// for mana abilities. A spell that adds a fixed kind of mana as it resolves uses
/// [`add_mana_of_kind`](crate::effect::build::add_mana_of_kind).
pub const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    card_with_shape(name, Shape::Single, faces)
}

/// A card with the given printed shape and faces.
///
/// # Panics
///
/// As the definition compiles, if the face count does not match the shape or a face says
/// something that no game could carry out ([`CardDef::check`]).
pub const fn card_with_shape(name: &'static str, shape: Shape, faces: &'static [Face]) -> CardDef {
    let card = CardDef {
        name,
        shape,
        faces,
        tokens: &[],
    };
    match card.check() {
        Ok(()) => card,
        Err(malformed) => panic!("{}", malformed.says()),
    }
}

impl CardDef {
    /// Fails to compile, in a constant, if [`CardDef::check`] rejects the card or one of the
    /// tokens and emblems it lists: what `vellum_card_build` writes for each card of a set crate.
    ///
    /// # Panics
    ///
    /// With what is wrong with the definition.
    pub const fn assert_well_formed(&self) {
        if let Err(malformed) = self.check() {
            panic!("{}", malformed.says());
        }
        let mut i = 0;
        while i < self.tokens.len() {
            if let Err(malformed) = self.tokens[i].check() {
                panic!("{}", malformed.says());
            }
            i += 1;
        }
    }

    /// Whether a face says that only a game for ante may have the card
    /// ([`crate::Ability::ONLY_FOR_ANTE`]).
    #[must_use]
    pub fn is_only_for_ante(&self) -> bool {
        (self.faces.iter()).any(|face| face.abilities.iter().any(crate::Ability::is_only_for_ante))
    }

    /// The tokens and emblems the card can create ([`CardDef::tokens`]).
    #[must_use]
    pub const fn creating(self, tokens: &'static [&'static CardDef]) -> CardDef {
        CardDef { tokens, ..self }
    }
}

impl Face {
    /// The amount this face's own text says the X of its spell is ([`crate::Governed::SpellXIs`]).
    /// A face with no {X} is not searched.
    #[must_use]
    pub fn defined_x(&self) -> Option<&'static crate::Amount> {
        if self.cost.x == 0 {
            return None;
        }
        self.abilities.iter().find_map(|ability| {
            if let crate::Governed::SpellXIs(amount) = ability.rule()?.what {
                Some(amount)
            } else {
                None
            }
        })
    }

    /// The amount this face's own text says the X of its spell can't be greater than
    /// ([`crate::Governed::SpellXAtMost`]).
    #[must_use]
    pub fn max_x(&self) -> Option<&'static crate::Amount> {
        self.abilities.iter().find_map(|ability| {
            if let crate::Governed::SpellXAtMost(max) = ability.rule()?.what {
                Some(max)
            } else {
                None
            }
        })
    }

    /// The permanents this face's own text says its spell can't target as it is cast
    /// ([`crate::Governed::CantTargetWhenCasting`]).
    pub fn cant_target_when_casting(&self) -> impl Iterator<Item = crate::Filter> {
        self.abilities.iter().filter_map(|ability| {
            if let crate::Governed::CantTargetWhenCasting(refused) = ability.rule()?.what {
                Some(refused)
            } else {
                None
            }
        })
    }

    /// The permanents one of which must be the spell's target for it to be cast as though it had
    /// flash: "You may cast this spell as though it had flash if it targets a permanent you control"
    /// is [`Face::flash_if`] of [`Condition::Is`](crate::Condition::Is) of the spell and
    /// [`Filter::Targets`](crate::Filter::Targets) of permanents. The definition check holds such a
    /// face to one target.
    #[must_use]
    pub const fn flash_if_targeting(&self) -> Option<crate::Filter> {
        if let Some(crate::Condition::Is(
            crate::Objects::This,
            crate::Filter::Targets {
                what:
                    crate::Recipients::Permanents(crate::Objects::All {
                        zone: crate::Zone::Battlefield,
                        filter,
                    }),
                only: false,
            },
        )) = self.flash_if
        {
            Some(*filter)
        } else {
            None
        }
    }

    /// Whether the controller of a permanent with this face is asked something as it enters
    /// because of what the face prints: by a replacement of its entering
    /// ([`crate::Replacement::asks_as_enters`]), or for the chapter it starts on, by read ahead
    /// ([`crate::Keywords::READ_AHEAD`]). An Aura put onto the battlefield without being cast
    /// asks too, which this does not say.
    #[must_use]
    pub fn asks_as_enters(&self) -> bool {
        self.keywords.contains(crate::Keywords::READ_AHEAD)
            || (self.abilities.iter()).any(|ability| {
                ability
                    .replacement()
                    .is_some_and(crate::Replacement::asks_as_enters)
            })
    }
}
