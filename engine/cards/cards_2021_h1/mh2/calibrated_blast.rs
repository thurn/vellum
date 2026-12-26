// Generated from the card store by `just card header`: notes go below the end marker.
//! Calibrated Blast {2}{R}
//! Instant
//!
//! Reveal cards from the top of your library until you reveal a nonland card. Put the revealed
//! cards on the bottom of your library in a random order. When you reveal a nonland card this way,
//! Calibrated Blast deals damage equal to that card's mana value to any target.
//! Flashback {3}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// The one nonland card among those revealed.
const NONLAND: Objects = matching(&Objects::Those, nonland());

pub static CARD: CardDef = Printed::CalibratedBlast
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            reveal_until(you(), nonland()),
            put_into_library(those(), LibraryPosition::BottomRandom),
            reflexive_carrying(
                Condition::Is(NONLAND, nonland()),
                1,
                &Amount::ManaValue(NONLAND),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}{R}"),
        parts: &[],
    }])
    .card();
