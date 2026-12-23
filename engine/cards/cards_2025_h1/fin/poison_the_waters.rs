// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison the Waters {1}{B}
//! Sorcery
//!
//! Choose one —
//! • All creatures get -1/-1 until end of turn.
//! • Target player reveals their hand. You choose an artifact or creature card from it. That player
//! discards that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonTheWaters
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
