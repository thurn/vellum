// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Wings {2}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or creature with flying. Surveil 1. (Look at the top card
//! of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 44c984d12619, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredWings
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), surveil(you(), 1)]))])
    .card();
