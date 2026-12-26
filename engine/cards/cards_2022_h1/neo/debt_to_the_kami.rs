// Generated from the card store by `just card header`: notes go below the end marker.
//! Debt to the Kami {2}{B}
//! Instant
//!
//! Choose one —
//! • Target opponent exiles a creature they control.
//! • Target opponent exiles an enchantment they control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DebtToTheKami
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                choose(
                    target_player(),
                    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sequence(&[
                choose(
                    target_player(),
                    permanents_controlled_by(&target_player(), Filter::Types(Types::ENCHANTMENT)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
