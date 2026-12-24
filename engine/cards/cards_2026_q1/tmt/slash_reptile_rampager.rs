// Generated from the card store by `just card header`: notes go below the end marker.
//! Slash, Reptile Rampager {3}{R}{R}
//! Legendary Creature — Mutant Berserker Turtle, 7/5
//!
//! Alliance — Whenever another creature you control enters, Slash deals 2 damage to each opponent.
//! Whenever Slash attacks, create a 2/2 red Mutant creature token.
// End of the generated card header.
// Provisional (unread 09b57e66cee7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Slash, Reptile Rampager
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::SlashReptileRampager
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
        whenever_attacks(&create_tokens(you(), &MUTANT, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card()
    .creating(&[&MUTANT]);
