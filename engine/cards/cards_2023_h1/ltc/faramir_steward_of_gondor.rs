// Generated from the card store by `just card header`: notes go below the end marker.
//! Faramir, Steward of Gondor {1}{W}{U}
//! Legendary Creature — Human Noble, 2/2
//!
//! Whenever a legendary creature you control with mana value 4 or greater enters, you become the
//! monarch.
//! At the beginning of your end step, if you're the monarch, create two 1/1 white Human Soldier
//! creature tokens.
// End of the generated card header.
// Provisional (unread 09f50396fcfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Faramir, Steward of Gondor
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
        mana_value_at_least(4),
    ])),
);
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::FaramirStewardOfGondor
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 2)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &HUMAN_SOLDIER]);
