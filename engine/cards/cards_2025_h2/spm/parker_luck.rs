// Generated from the card store by `just card header`: notes go below the end marker.
//! Parker Luck {2}{B}
//! Enchantment
//!
//! At the beginning of your end step, two target players each reveal the top card of their library.
//! They each lose life equal to the mana value of the card revealed by the other player. Then they
//! each put the card they revealed into their hand.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Two target players".
const THEY: Players = target_player();

pub static CARD: CardDef = Printed::ParkerLuck
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec {
                count: 2,
                ..TargetSpec::player()
            })
            .effect(&sequence(&[
                Effect::Reveal(top_of_library(&THEY, 1)),
                for_each_player(
                    THEY,
                    &Effect::LoseLife {
                        player: that_player(),
                        amount: Amount::ManaValue(Objects::RevealedBy(&each_player_other_than(
                            &that_player(),
                        ))),
                    },
                ),
                Effect::ReturnToHand(Objects::RevealedBy(&THEY)),
            ])),
    ])
    .card();
