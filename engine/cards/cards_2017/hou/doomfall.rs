// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomfall {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent exiles a creature they control.
//! • Target opponent reveals their hand. You choose a nonland card from it. Exile that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doomfall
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
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
