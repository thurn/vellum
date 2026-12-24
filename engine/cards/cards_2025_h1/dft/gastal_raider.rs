// Generated from the card store by `just card header`: notes go below the end marker.
//! Gastal Raider {2}{B}
//! Creature — Vampire Rogue, 2/1
//!
//! Start your engines!
//! When this creature enters, target opponent reveals their hand. You choose an instant or sorcery
//! card from it. That player discards that card.
//! Max speed — This creature gets +1/+1 and has menace.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GastalRaider
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), instant_or_sorcery()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        })),
    ])
    .card();
