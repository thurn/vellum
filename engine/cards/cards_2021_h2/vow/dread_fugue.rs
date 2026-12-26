// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Fugue {B}
//! Sorcery
//!
//! Cleave {2}{B} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Target player reveals their hand. You choose a nonland card from it [with mana value 2 or less].
//! That player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadFugue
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
                        Filter::All(&[nonland(), mana_value_at_most(2)]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
    ])
    .casting(&[CastingOption::cleave(mana("{2}{B}"), 1)])
    .card();
