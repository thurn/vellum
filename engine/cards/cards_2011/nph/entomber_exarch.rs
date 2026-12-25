// Generated from the card store by `just card header`: notes go below the end marker.
//! Entomber Exarch {2}{B}{B}
//! Creature — Phyrexian Cleric, 2/2
//!
//! When this creature enters, choose one —
//! • Return target creature card from your graveyard to your hand.
//! • Target opponent reveals their hand. You choose a noncreature card from it. That player
//! discards that card.
// End of the generated card header.
// Provisional (unread 45a356504aaa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntomberExarch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    reveal(hand_of(&target_player())),
                    choose(
                        you(),
                        cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::Not(&Filter::Types(Types::CREATURE)),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                ]),
                &[TargetSpec::opponent()],
            ),
        ])),
    ])
    .card();
