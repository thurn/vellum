// Generated from the card store by `just card header`: notes go below the end marker.
//! Avengers: Under Siege {2}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create two 2/1 black Villain creature tokens with menace.
//! II — This Saga deals 2 damage to each non-Villain creature and each opponent.
//! III — Create a Treasure token for each Villain you control.
// End of the generated card header.
// Provisional (unread 70498b225c74, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Avengers: Under Siege
use crate::tokens::TREASURE;
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::AvengersUnderSiege
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &VILLAIN, 2)),
        Ability::chapter(2).effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Villain)),
                ])),
            ),
            amount: Amount::Fixed(2),
        }),
        Ability::chapter(3).effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&VILLAIN, &TREASURE]);
