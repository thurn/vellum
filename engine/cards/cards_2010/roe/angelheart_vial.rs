// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelheart Vial {5}
//! Artifact
//!
//! Whenever you're dealt damage, you may put that many charge counters on this artifact.
//! {2}, {T}, Remove four charge counters from this artifact: You gain 2 life and draw a card.
// End of the generated card header.
// Provisional (unread f032713d3522, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelheartVial
    .abilities(&[
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(&may(
            you(),
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Charge,
                count: Amount::Carried,
            },
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Charge, 4)],
        ))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
