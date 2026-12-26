// Generated from the card store by `just card header`: notes go below the end marker.
//! Acquisitions Expert {1}{B}
//! Creature — Human Rogue, 1/2
//!
//! When this creature enters, target opponent reveals a number of cards from their hand equal to
//! the number of creatures in your party. You choose one of those cards. That player discards that
//! card. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcquisitionsExpert
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Party(Players::You),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
        ]))])
    .card();
