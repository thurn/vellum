// Generated from the card store by `just card header`: notes go below the end marker.
//! Olog-hai Crusher {3}{R}
//! Creature — Troll Soldier, 4/4
//!
//! Trample
//! This creature can't block unless you control a Goblin or Orc.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OlogHaiCrusher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ]),
                Filter::Whose(&Players::You),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
