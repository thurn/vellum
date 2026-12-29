// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Fist, Hero for Hire {1}{R}
//! Legendary Creature — Human Mercenary Hero, 2/2
//!
//! Trample
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Power-up — {7}{R}: Iron Fist deals 5 damage divided as you choose among up to five targets. Put
//! five +1/+1 counters on Iron Fist. (Activate each power-up ability only once. Reduce the cost by
//! his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronFistHeroForHire
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::mana(mana("{7}{R}")))
            .power_up()
            .target(&TargetSpec::any_target().range(1, 5))
            .effect(&sequence(&[
                deal_divided(5),
                add_counters(this(), CounterKind::PlusOne, 5),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
