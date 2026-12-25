// Generated from the card store by `just card header`: notes go below the end marker.
//! The Elder Dragon War {2}{R}{R}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — This Saga deals 2 damage to each creature and each opponent.
//! II — Discard any number of cards, then draw that many cards.
//! III — Create a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Elder Dragon War
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TheElderDragonWar
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&Effect::DealDamage {
            to: Recipients::Both(each_opponent(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        }),
        Ability::chapter(2).effect(&sequence(&[
            discard_up_to(you(), 255),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::chapter(3).effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card()
    .creating(&[&DRAGON]);
