// Generated from the card store by `just card header`: notes go below the end marker.
//! Proteus Machine {3}
//! Artifact Creature — Shapeshifter, 2/2
//!
//! Morph {0} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! When this creature is turned face up, it becomes the creature type of your choice. (This effect
//! lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 330b8b6262d2, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProteusMachine
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::Indefinite,
        ))],
    )
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Creature)),
    ])])
    .casting(&[CastingOption::Morph(Cost::mana(ManaCost::NONE))])
    .card();
