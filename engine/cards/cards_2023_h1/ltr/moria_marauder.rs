// Generated from the card store by `just card header`: notes go below the end marker.
//! Moria Marauder {R}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Double strike
//! Whenever a Goblin or Orc you control deals combat damage to a player, exile the top card of your
//! library. You may play that card this turn.
// End of the generated card header.
// Provisional (unread f02882725986, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MoriaMarauder
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ]),
            Filter::All(&[Filter::Subtype(Subtype::Orc), Filter::Whose(&Players::You)]),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
