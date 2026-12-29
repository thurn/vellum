// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurgo Stormrender {R}{W}{B}
//! Legendary Creature — Orc Warrior, 3/3
//!
//! Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior
//! creature token. Sacrifice it at the beginning of the next end step.)
//! Whenever a creature token you control leaves the battlefield, draw a card if it was attacking.
//! Otherwise, each opponent loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static WARRIOR: CardDef = Token::WarriorToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::ZurgoStormrender
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(1),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
        Ability::triggered(&TRIGGER_1).effect(&if_else(
            Condition::Is(Objects::TriggeredOn, Filter::Attacking),
            &draw(you(), 1),
            &lose_life(each_opponent(), 1),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
