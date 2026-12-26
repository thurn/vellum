// Generated from the card store by `just card header`: notes go below the end marker.
//! Naomi, Pillar of Order {3}{W}{B}
//! Legendary Creature — Human Advisor, 4/4
//!
//! Whenever Naomi enters or attacks, if you control an artifact and an enchantment, create a 2/2
//! white Samurai creature token with vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Naomi, Pillar of Order
static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::VIGILANCE).card();

const ARTIFACT_AND_ENCHANTMENT: Condition = Condition::All(&[
    exists(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ]))),
    exists(&permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        yours(),
    ]))),
]);

pub static CARD: CardDef = Printed::NaomiPillarOfOrder
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .only_if(&ARTIFACT_AND_ENCHANTMENT)
            .effect(&create_tokens(you(), &SAMURAI, 1)),
    ])
    .card()
    .creating(&[&SAMURAI]);
