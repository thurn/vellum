// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingmantle Chaplain {3}{W}
//! Creature — Human Cleric, 0/3
//!
//! Defender
//! When this creature enters, create a 1/1 white Bird creature token with flying for each creature
//! with defender you control.
//! Whenever another creature you control with defender enters, create a 1/1 white Bird creature
//! token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wingmantle Chaplain
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::DEFENDER),
    ])),
);

pub static CARD: CardDef = Printed::WingmantleChaplain
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &BIRD,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::DEFENDER),
            ]))),
            Arrival::NONE,
        )),
        Ability::triggered(&TRIGGER_1).effect(&create_tokens(you(), &BIRD, 1)),
    ])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
