// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizkopa Confessor {3}{W}{B}
//! Creature — Human Cleric, 1/3
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! When this creature enters, pay any amount of life. Target opponent reveals that many cards from
//! their hand. You choose one of them and exile it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizkopaConfessor
    .abilities(&[
        Ability::EXTORT,
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay_any_life(you()),
                Effect::ChooseCards {
                    player: target_player(),
                    among: hand_of(&target_player()),
                    count: Amount::ThatMany,
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                reveal(those()),
                choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                exile(those()),
            ])),
    ])
    .card();
