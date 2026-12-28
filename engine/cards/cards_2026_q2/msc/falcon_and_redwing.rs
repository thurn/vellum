// Generated from the card store by `just card header`: notes go below the end marker.
//! Falcon and Redwing {2}{W}
//! Legendary Creature — Human Bird Hero, 1/2
//!
//! Flying
//! Whenever Falcon and Redwing deal combat damage to a player, create that many 1/1 white Bird
//! creature tokens with flying, then put a +1/+1 counter on Falcon and Redwing.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Falcon and Redwing
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FalconAndRedwing
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            create_tokens_arriving(you(), &BIRD, Amount::Carried, Arrival::NONE),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&BIRD]);
