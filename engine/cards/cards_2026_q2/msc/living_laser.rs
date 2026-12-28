// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Laser {4}{R}
//! Legendary Creature — Elemental Villain, 4/4
//!
//! Haste
//! Whenever Living Laser attacks, for each card you've discarded this turn, create a token that's a
//! copy of Living Laser, except the token isn't legendary. The tokens enter tapped and attacking.
//! Exile the tokens at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLaser
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            create_copies_arriving(
                you(),
                this(),
                Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
                Some(ExceptIx::new(0)),
                &Arrival::attacking(each_opponent()),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::The(ReferenceNoun::Token)),
        (3, Reference::The(ReferenceNoun::Token)),
        (4, Reference::The(ReferenceNoun::Token)),
    ])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
