// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral, Crackling Wit {2}{U}{R}
//! Legendary Planeswalker — Ral, loyalty 4
//!
//! Whenever you cast a noncreature spell, put a loyalty counter on Ral.
//! +1: Create a 1/1 blue and red Otter creature token with prowess.
//! −3: Draw three cards, then discard two cards.
//! −10: Draw three cards. You get an emblem with "Instant and sorcery spells you cast have storm."
//! (Whenever you cast an instant or sorcery spell, copy it for each spell cast before it this
//! turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static OTTER: CardDef = Token::OtterToken.abilities(&[Ability::prowess()]).card();

pub static EMBLEM: CardDef = card(
    "Ral, Crackling Wit Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::spells_have_storm(&Trigger::casts(
            Players::You,
            instant_or_sorcery(),
        ))]),
    ],
);

pub static CARD: CardDef = Printed::RalCracklingWit
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Loyalty,
            1,
        )),
        Ability::loyalty(1).effect(&create_tokens(you(), &OTTER, 1)),
        Ability::loyalty(-3).effect(&sequence(&[draw(you(), 3), discard(you(), 2)])),
        Ability::loyalty(-10).effect(&sequence(&[draw(you(), 3), get_emblem(you(), &EMBLEM)])),
    ])
    .card()
    .creating(&[&OTTER, &EMBLEM]);
