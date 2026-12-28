// Generated from the card store by `just card header`: notes go below the end marker.
//! Measure of Wickedness {3}{B}
//! Enchantment
//!
//! At the beginning of your end step, sacrifice this enchantment and you lose 8 life.
//! Whenever another card is put into your graveyard from anywhere, target opponent gains control of
//! this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeasureOfWickedness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            sacrifice(this()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Fixed(8),
            },
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::Another(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .target(&TargetSpec::opponent())
        .effect(&modify(
            this(),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        )),
    ])
    .card();
