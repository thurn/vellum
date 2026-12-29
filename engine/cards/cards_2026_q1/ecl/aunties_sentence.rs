// Generated from the card store by `just card header`: notes go below the end marker.
//! Auntie's Sentence {1}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent reveals their hand. You choose a nonland permanent card from it. That player
//! discards that card.
//! • Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuntiesSentence
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::ONE,
        &[
            Mode::new(
                &sequence(&[
                    reveal(hand_of(&target_player())),
                    choose(
                        you(),
                        cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::All(&[nonland(), Filter::Types(Types::PERMANENT)]),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                ]),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-2, -2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
