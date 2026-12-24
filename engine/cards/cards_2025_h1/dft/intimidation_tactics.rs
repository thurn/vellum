// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidation Tactics {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose an artifact or creature card from it. Exile that
//! card.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntimidationTactics
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), creature()]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ])),
        Ability::cycling(mana("{3}")),
    ])
    .card();
