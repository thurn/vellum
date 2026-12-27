// Generated from the card store by `just card header`: notes go below the end marker.
//! Oona's Blackguard {1}{B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! Each other Rogue creature you control enters with an additional +1/+1 counter on it.
//! Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, that
//! player discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OonasBlackguard
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Rogue),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&discard(that_player(), 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
