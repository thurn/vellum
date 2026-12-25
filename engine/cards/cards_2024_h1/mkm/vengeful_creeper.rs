// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Creeper {4}{G}
//! Creature — Plant Elemental, 5/5
//!
//! Disguise {5}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, destroy target artifact or enchantment an opponent
//! controls.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulCreeper
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{5}{G}")))])
    .card();
