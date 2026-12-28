// Generated from the card store by `just card header`: notes go below the end marker.
//! Dune-Brood Nephilim {B}{R}{G}{W}
//! Creature — Nephilim, 3/3
//!
//! Whenever this creature deals combat damage to a player, create a 1/1 colorless Sand creature
//! token for each land you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAND: CardDef = Token::SandToken.card();

pub static CARD: CardDef = Printed::DuneBroodNephilim
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(
                you(),
                &SAND,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&SAND]);
