// Generated from the card store by `just card header`: notes go below the end marker.
//! Resilient Roadrunner {1}{R}
//! Creature — Bird, 2/2
//!
//! Haste, protection from Coyotes
//! {3}: This creature can't be blocked this turn except by creatures with haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResilientRoadrunner
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                SourceClass::Subtype(Subtype::Coyote),
            ))],
        }),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();
