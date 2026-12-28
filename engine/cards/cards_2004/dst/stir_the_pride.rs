// Generated from the card store by `just card header`: notes go below the end marker.
//! Stir the Pride {4}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+2 until end of turn.
//! • Until end of turn, creatures you control gain "Whenever this creature deals damage, you gain
//! that much life."
//! Entwine {1}{W} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirThePride
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
