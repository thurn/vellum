// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Shared Purpose {3}{W}
//! Legendary Enchantment Creature — Shrine, 1/3
//!
//! Vigilance
//! At the beginning of your end step, you may pay {1}. If you do, create a 1/1 colorless Spirit
//! creature token for each Shrine you control.
// End of the generated card header.
// Phase draft d46a91c8f8d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Go-Shintai of Shared Purpose
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::GoShintaiOfSharedPurpose
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &create_tokens_arriving(
                    you(),
                    &SPIRIT,
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Shrine),
                        Filter::Whose(&Players::You),
                    ]))),
                    Arrival::NONE,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&SPIRIT]);
