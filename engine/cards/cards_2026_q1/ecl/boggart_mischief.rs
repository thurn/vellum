// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Mischief {2}{B}
//! Kindred Enchantment — Goblin
//!
//! When this enchantment enters, you may blight 1. If you do, create two 1/1 black and red Goblin
//! creature tokens. (To blight 1, put a -1/-1 counter on a creature you control.)
//! Whenever a Goblin creature you control dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boggart Mischief
static GOBLIN: CardDef = Token::GoblinToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoggartMischief
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &Effect::Keyword(&KeywordEffect::Blight {
                    player: Players::You,
                    count: Amount::Fixed(1),
                }),
            ),
            if_then(Condition::Did, &create_tokens(you(), &GOBLIN, 2)),
        ])),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
