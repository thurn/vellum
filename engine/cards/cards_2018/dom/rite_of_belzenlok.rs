// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Belzenlok {2}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create two 0/1 black Cleric creature tokens.
//! III — Create a 6/6 black Demon creature token with flying, trample, and "At the beginning of
//! your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rite of Belzenlok
static CLERIC: CardDef = Token::ClericToken.card();
static DEMON: CardDef = Token::DemonToken
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            if_then(
                Condition::Not(&Condition::Did),
                &deal_damage_to(you(), 6),
            ),
        ])),
    ])
    .card();

pub static CARD: CardDef = Printed::RiteOfBelzenlok
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &CLERIC, 2)),
        Ability::chapter(3).effect(&create_tokens(you(), &DEMON, 1)),
    ])
    .card()
    .creating(&[&CLERIC, &DEMON]);
