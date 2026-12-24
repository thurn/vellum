// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashes to Ashes {1}{B}{B}
//! Sorcery
//!
//! Exile two target nonartifact creatures. Ashes to Ashes deals 5 damage to you.
// End of the generated card header.
// Provisional (unread d309faf174f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshesToAshes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&sequence(&[exile(target()), deal_damage_to(you(), 5)]))])
    .card();
