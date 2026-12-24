// Generated from the card store by `just card header`: notes go below the end marker.
//! Getaway Glamer {W}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Exile target nontoken creature. Return it to the battlefield under its owner's control
//!   at the beginning of the next end step.
//! + {2} — Destroy target creature if no other creature has greater power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GetawayGlamer
    .abilities(&[
        Ability::modal(&Modal::spree(&[
            Mode::new(
                &sequence(&[exile(target()), delay_with(1, those())]),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Token),
                ]))],
            )
            .costed(mana("{1}"), None),
            Mode::new(
                &if_then(
                    Condition::Compare(
                        Amount::Power(target()),
                        Comparison::AtLeast,
                        Amount::Greatest(Stat::Power, &permanents(creature())),
                    ),
                    &destroy(target()),
                ),
                &[TargetSpec::creature()],
            )
            .costed(mana("{2}"), None),
        ])),
        // The delayed return of the first mode.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
