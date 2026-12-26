// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Vigilante {3}{G}
//! Creature — Insect Druid Mutant, 3/2
//!
//! Morph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 14d57847a824, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoVigilante
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{G}")))])
    .card();
