// Generated from the card store by `just card header`: notes go below the end marker.
//! Rats of Rath {1}{B}
//! Creature — Rat, 2/1
//!
//! {B}: Destroy target artifact, creature, or land you control.
// End of the generated card header.
// Provisional (unread 4c5efacf9780, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RatsOfRath
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
