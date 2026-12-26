// Generated from the card store by `just card header`: notes go below the end marker.
//! Flames of the Raze-Boar {5}{R}
//! Instant
//!
//! Flames of the Raze-Boar deals 4 damage to target creature an opponent controls. Then Flames of
//! the Raze-Boar deals 2 damage to each other creature that player controls if you control a
//! creature with power 4 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FEROCIOUS_CREATURES: Objects =
    permanents(Filter::All(&[creature(), yours(), power_at_least(4)]));
static THE_TARGET: Objects = target();
static THEIR_CONTROLLER: Players = Players::ControllerOf(target());
static THEIR_OTHERS: Filter = Filter::All(&[creature(), Filter::Not(&Filter::OneOf(&THE_TARGET))]);

pub static CARD: CardDef = Printed::FlamesOfTheRazeBoar
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            if_then(
                Condition::Compare(
                    Amount::Count(&FEROCIOUS_CREATURES),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents_controlled_by(
                        &THEIR_CONTROLLER,
                        THEIR_OTHERS,
                    )),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .card();
