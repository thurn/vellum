// Generated from the card store by `just card header`: notes go below the end marker.
//! General Kreat, the Boltbringer {2}{R}
//! Legendary Creature — Goblin Soldier, 2/2
//!
//! Whenever one or more Goblins you control attack, create a 1/1 red Goblin creature token that's
//! tapped and attacking.
//! Whenever another creature you control enters, General Kreat deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: General Kreat, the Boltbringer
static GOBLIN: CardDef = Token::GoblinToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GeneralKreatTheBoltbringer
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Goblin),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&create_attacking_tokens(you(), &GOBLIN, 1, each_opponent())),
        Ability::triggered(&TRIGGER_1).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card()
    .creating(&[&GOBLIN]);
