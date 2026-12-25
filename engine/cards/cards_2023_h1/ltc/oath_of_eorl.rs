// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Eorl {3}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create two 1/1 white Human Soldier creature tokens.
//! II — Create two 2/2 red Human Knight creature tokens with trample and haste.
//! III — Put an indestructible counter on up to one target Human. You become the monarch.
// End of the generated card header.
// Provisional (unread b6a72c78bdc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oath of Eorl
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();
static HUMAN_KNIGHT: CardDef = Token::HumanKnightToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::OathOfEorl
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &HUMAN_SOLDIER, 2)),
        Ability::chapter(2).effect(&create_tokens(you(), &HUMAN_KNIGHT, 2)),
        Ability::chapter(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Human),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Indestructible, 1),
                become_monarch(you()),
            ])),
    ])
    .card()
    .creating(&[
        &HUMAN_SOLDIER,
        &HUMAN_KNIGHT,
        &crate::designations::THE_MONARCH,
    ]);
