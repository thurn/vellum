// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract the Truth {1}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent reveals their hand. You may choose a creature, enchantment, or planeswalker
//! card from it. That player discards that card.
//! • Target opponent sacrifices an enchantment of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractTheTruth
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                may_choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::Types(
                            Types::CREATURE
                                .union(Types::ENCHANTMENT)
                                .union(Types::PLANESWALKER),
                        ),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
