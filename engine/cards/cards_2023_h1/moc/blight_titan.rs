// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Titan {4}{B}{B}
//! Creature — Phyrexian Giant, 6/6
//!
//! Deathtouch
//! Whenever this creature enters or attacks, mill two cards, then incubate X, where X is the number
//! of creature cards in your graveyard. (Create an Incubator token with X +1/+1 counters on it and
//! "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread 0dfb819db5b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[
    mill(you(), 2),
    Effect::Keyword(&crate::tokens::incubate(Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::CREATURE),
    )))),
]);

pub static CARD: CardDef = Printed::BlightTitan
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0)
            .in_paragraph_before()
            .where_x(),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
