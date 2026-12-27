// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Phenax {2}{B}{B}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, target player reveals a number of cards from their hand equal to your
//! devotion to black. You choose one of them. That player discards that card. (Each {B} in the mana
//! costs of permanents you control counts toward your devotion to black.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfPhenax
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
        ]))])
    .card();
