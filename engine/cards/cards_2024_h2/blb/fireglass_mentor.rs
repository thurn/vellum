// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireglass Mentor {B}{R}
//! Creature — Lizard Warlock, 2/1
//!
//! At the beginning of your second main phase, if an opponent lost life this turn, exile the top
//! two cards of your library. Choose one of them. Until end of turn, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireglassMentor
    .abilities(&[Ability::triggered(
        &const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) },
    )
    .only_if(&const { Condition::LostLifeThisTurn(Players::EachOpponent) })
    .effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
