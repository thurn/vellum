// Generated from the card store by `just card header`: notes go below the end marker.
//! Cindering Cutthroat {2}{B/R}
//! Creature — Lizard Assassin, 3/2
//!
//! This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
//! {1}{B/R}: This creature gains menace until end of turn. (It can't be blocked except by two or
//! more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderingCutthroat
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::LostLifeThisTurn(Players::EachOpponent)),
        Ability::activated(Cost::mana(mana("{1}{B/R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
