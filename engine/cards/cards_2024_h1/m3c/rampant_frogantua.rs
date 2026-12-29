// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampant Frogantua {2}{G}
//! Creature — Frog, 3/3
//!
//! Trample
//! This creature gets +10/+10 for each player who has lost the game.
//! Whenever this creature deals combat damage to a player, you may mill that many cards. Put any
//! number of land cards from among them onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TEN_PER_LOST: Amount = Amount::Times(10, &Amount::PlayersLost);

pub static CARD: CardDef = Printed::RampantFrogantua
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::pt_by(
                &TEN_PER_LOST,
                &TEN_PER_LOST,
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &Effect::Mill {
                    player: you(),
                    count: Amount::Carried,
                },
            ),
            choose_any_number(
                you(),
                Objects::Matching(&those(), land()),
                Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(you()),
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
