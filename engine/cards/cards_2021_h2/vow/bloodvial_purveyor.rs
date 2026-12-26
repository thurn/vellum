// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodvial Purveyor {2}{B}{B}
//! Creature — Vampire, 5/6
//!
//! Flying, trample
//! Whenever an opponent casts a spell, that player creates a Blood token. (It's an artifact with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each Blood token defending
//! player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodvialPurveyor
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&create_tokens(that_player(), &BLOOD, 1)),
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Blood),
                    Filter::Whose(&Players::DefendingPlayer),
                    Filter::Token,
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BLOOD]);
