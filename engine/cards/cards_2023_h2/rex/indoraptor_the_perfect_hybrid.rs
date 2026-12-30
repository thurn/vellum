// Generated from the card store by `just card header`: notes go below the end marker.
//! Indoraptor, the Perfect Hybrid {1}{B/G}{R}
//! Legendary Creature — Dinosaur Mutant, 3/1
//!
//! Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is the damage dealt to
//! your opponents this turn.)
//! Menace
//! Enrage — Whenever Indoraptor is dealt damage, choose an opponent at random. Indoraptor deals
//! damage equal to its power to that player unless they sacrifice a nontoken creature of their
//! choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(Filter::All(&[creature(), nontoken()]))];
static BITE: Effect = damage_from(
    this(),
    &Recipients::Players(Players::Chosen),
    Amount::Power(this()),
);

pub static CARD: CardDef = Printed::IndoraptorThePerfectHybrid
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::bloodthirst_x(),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: false,
            }),
            unless(&BITE, Players::Chosen, Cost::of_parts(&SACRIFICE)),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Enrage")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
