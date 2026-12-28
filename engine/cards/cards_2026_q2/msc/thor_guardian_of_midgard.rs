// Generated from the card store by `just card header`: notes go below the end marker.
//! Thor, Guardian of Midgard {3}{R}{R}
//! Legendary Creature — God Warrior Hero, 5/5
//!
//! Flying
//! Whenever a source you control deals noncombat damage to an opponent, you may exile that many
//! cards from the top of your library. You may play those cards this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
pub static CARD: CardDef = Printed::ThorGuardianOfMidgard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&sequence(&[
        may(
            you(),
            &exile(top_of_library_amount(&you(), &Amount::Carried)),
        ),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();
