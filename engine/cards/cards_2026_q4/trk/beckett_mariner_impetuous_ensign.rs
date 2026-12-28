// Generated from the card store by `just card header`: notes go below the end marker.
//! Beckett Mariner, Impetuous Ensign {1}{R}
//! Legendary Creature — Human Officer, 2/1
//!
//! First strike
//! Reckless Behavior — Whenever Beckett Mariner becomes tapped, put a promotion counter on her.
//! Then if there are three or more promotion counters on her, remove those counters and she deals 2
//! damage to each opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeckettMarinerImpetuousEnsign
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            add_counters(this(), CounterKind::Promotion, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Promotion),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &sequence(&[
                    remove_all_counters_of_kind_from_this(CounterKind::Promotion),
                    deal_damage_to(each_opponent(), 2),
                ]),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Reckless Behavior")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
