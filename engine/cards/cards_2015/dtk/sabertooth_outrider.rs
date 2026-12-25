// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabertooth Outrider {3}{R}
//! Creature — Human Warrior, 4/2
//!
//! Trample
//! Formidable — Whenever this creature attacks, if creatures you control have total power 8 or
//! greater, this creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 1b92908cb5fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabertoothOutrider
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
