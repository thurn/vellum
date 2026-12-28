// Generated from the card store by `just card header`: notes go below the end marker.
//! The Thing, Ben Grimm {5}{G}
//! Legendary Creature — Human Hero, 7/7
//!
//! Trample
//! Whenever one or more Heroes you control deal damage to a player, put two +1/+1 counters on The
//! Thing.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever one or more Heroes you control deal damage to a player", combat damage or not.
const HEROES_DEAL_DAMAGE: Trigger = Trigger::deals_damage_to(
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
    Players::EachPlayer,
    false,
)
.batched();

pub static CARD: CardDef = Printed::TheThingBenGrimm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&HEROES_DEAL_DAMAGE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THING: &str = Card::TheThingBenGrimm;
    const HERO: &str = Card::SpiderWomanSecretAgent;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two Heroes that damage a player together make The Thing grow once")
                .interaction(&[HERO])
                .battlefield(P0, &[THING, HERO])
                .actions(&[
                    ME.attacks_with(THING),
                    ME.attacks_with(HERO),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(12),
                    ME.counters(THING, CounterKind::PlusOne, 2),
                ]),
        ];
}
