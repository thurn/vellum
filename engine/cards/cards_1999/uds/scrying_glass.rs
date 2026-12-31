// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrying Glass {2}
//! Artifact
//!
//! {3}, {T}: Choose a number greater than 0 and a color. Target opponent reveals their hand. If
//! that opponent reveals exactly the chosen number of cards of the chosen color, you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScryingGlass
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_value(
                    you(),
                    ChosenKind::Number {
                        min: 1,
                        max: u8::MAX,
                    },
                ),
                choose_value(you(), ChosenKind::Color),
                reveal(hand_of(&target_player())),
                if_then(
                    Condition::Compare(
                        Amount::Count(&cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::Chosen(ChosenKind::Color),
                        )),
                        Comparison::Equal,
                        Amount::ChosenNumber,
                    ),
                    &draw(you(), 1),
                ),
            ]))],
    )
    .card();
