// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Dusk {1}{B}{B}
//! Creature — Human Knight, 2/2
//!
//! {B}{B}: Destroy target creature blocking this creature.
// End of the generated card header.
// Provisional (unread 0133b4aafe84, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfDusk
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
