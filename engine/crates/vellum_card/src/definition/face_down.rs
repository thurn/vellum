//! The faces of face-down spells and permanents.

use super::Face;
use crate::ability::Ability;
use crate::characteristics::{Subtype, Subtypes, Types};
use crate::cost::Cost;
use crate::mana::ManaCost;
use crate::words::SubtypeWords;

/// What a face-down permanent is
/// ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)): "A permanent that enters
/// the battlefield face down also has these characteristics unless otherwise specified by the
/// effect that put it onto the battlefield face down": "a 2/2 face-down creature with no text,
/// no name, no subtypes, and no mana cost." These are its copiable values, applied in layer 1b
/// ([CR 613.2b](https://yawgatog.com/resources/magic-rules/#R6132b)): "Face-down spells and
/// permanents have their characteristics modified as defined in rule 708.2." A manifested
/// permanent (CR 701.40a) and a morph or megamorph spell list the same values.
pub static FACE_DOWN: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    ..Face::EMPTY
};

/// What a cloaked or disguised permanent is, the face [`FaceIx::DOWN_WARD`]: [`FACE_DOWN`]'s
/// values with ward {2} ([CR 702.168b](https://yawgatog.com/resources/magic-rules/#R702168b)):
/// "It becomes a 2/2 face-down creature card with ward {2}, no name, no subtypes, and no mana
/// cost."
pub static FACE_DOWN_WARD: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    abilities: &[Ability::ward(Cost::mana(ManaCost::generic(2)))],
    ..Face::EMPTY
};

/// What a card is that Tezzeret, Cruel Machinist put onto the battlefield face down, the face
/// [`FaceIx::DOWN_ARTIFACT_5_5`]: "They're 5/5 artifact creatures." The effect specifies those
/// characteristics, and the rest are [`FACE_DOWN`]'s
/// ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)): "A permanent that enters
/// the battlefield face down also has these characteristics unless otherwise specified by the
/// effect that put it onto the battlefield face down".
pub static FACE_DOWN_ARTIFACT_5_5: Face = Face {
    types: Types::ARTIFACT.union(Types::CREATURE),
    power: Some(5),
    toughness: Some(5),
    ..Face::EMPTY
};

const fn face_down_land(subtype: Subtype) -> Face {
    Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[subtype])),
        ..Face::EMPTY
    }
}

/// What a card is that an effect put onto the battlefield face down as a basic land
/// ([`crate::KeywordEffect::ReturnFaceDownLand`]), in [`crate::BasicLandTypes::SUBTYPES`] order:
/// Plains, Island, Swamp, Mountain, Forest ([CR 708.2a]). Each has only the land card type, the
/// one basic land subtype, and the intrinsic mana ability that subtype grants (CR 305.6).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
pub static FACE_DOWN_LANDS: [Face; 5] = [
    face_down_land(Subtype::Plains),
    face_down_land(Subtype::Island),
    face_down_land(Subtype::Swamp),
    face_down_land(Subtype::Mountain),
    face_down_land(Subtype::Forest),
];

/// The creature types of [`FACE_DOWN_TYPED_ARTIFACTS`], in the same order. A card that turns cards
/// face down as artifact creatures of another type adds it here, with its face, its
/// [`FaceIx`] and its card in [`crate::FACE_DOWN_TYPED_ARTIFACT_CARDS`].
///
/// [`FaceIx`]: crate::FaceIx
pub const FACE_DOWN_ARTIFACT_SUBTYPES: [Subtype; 1] = [Subtype::Cyberman];

/// What a card is that an effect made a face-down 2/2 artifact creature of one creature type
/// ([`crate::FaceDownWay::TypedArtifactCreature`]): "It's a 2/2 Cyberman artifact creature." The
/// effect lists those characteristics, and the rest are [`FACE_DOWN`]'s ([CR 708.2a]): no text,
/// no name and no mana cost, so it has no color.
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
pub static FACE_DOWN_TYPED_ARTIFACTS: [Face; 1] = [Face {
    types: Types::ARTIFACT.union(Types::CREATURE),
    subtypes: SubtypeWords::new(Subtypes::of(&[FACE_DOWN_ARTIFACT_SUBTYPES[0]])),
    power: Some(2),
    toughness: Some(2),
    ..Face::EMPTY
}];

/// Whether `face` is what a face-down spell or permanent is, [`FACE_DOWN`],
/// [`FACE_DOWN_WARD`], [`FACE_DOWN_ARTIFACT_5_5`], one of [`FACE_DOWN_LANDS`] or one of
/// [`FACE_DOWN_TYPED_ARTIFACTS`]: the face a spell cast face down has, which "face-down spells" asks of it ([CR 708.4]): "effects that care about
/// the characteristics of a spell will see only the face-down spell’s characteristics".
///
/// [CR 708.4]: https://yawgatog.com/resources/magic-rules/#R7084
pub fn is_face_down_face(face: &Face) -> bool {
    std::ptr::eq(face, &raw const FACE_DOWN)
        || std::ptr::eq(face, &raw const FACE_DOWN_WARD)
        || std::ptr::eq(face, &raw const FACE_DOWN_ARTIFACT_5_5)
        || (FACE_DOWN_LANDS.iter())
            .chain(&FACE_DOWN_TYPED_ARTIFACTS)
            .any(|down| std::ptr::eq(face, down))
}
