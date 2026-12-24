// Generated from the card store by `just card header`: notes go below the end marker.
//! Equilibrium Adept {3}{R}
//! Creature — Dog Monk, 2/4
//!
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
//! Flurry — Whenever you cast your second spell each turn, this creature gains double strike until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EquilibriumAdept
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Flurry")])
    .card();
