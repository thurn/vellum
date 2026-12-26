// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Market Tycoon {R}{G}
//! Creature — Cat Rogue, 2/2
//!
//! At the beginning of your upkeep, this creature deals 2 damage to you for each Treasure you
//! control.
//! {T}: Create a Treasure token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BlackMarketTycoon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Treasure),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            },
        ),
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
