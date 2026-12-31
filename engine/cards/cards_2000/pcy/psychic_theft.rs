// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Theft {1}{U}
//! Sorcery
//!
//! Target player reveals their hand. You choose an instant or sorcery card from it and exile that
//! card. You may cast that card for as long as it remains exiled. At the beginning of the next end
//! step, if you haven't cast the card, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicTheft
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::INSTANT),
                            Filter::Types(Types::SORCERY),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
                permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLAIN),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
