// Generated from the card store by `just card header`: notes go below the end marker.
//! Ark of Hunger {2}{R}{W}
//! Artifact
//!
//! Whenever one or more cards leave your graveyard, this artifact deals 1 damage to each opponent
//! and you gain 1 life.
//! {T}: Mill a card. You may play that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArkOfHunger
    .abilities(&[
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::TAP)
            .effect(&sequence(&[mill(you(), 1), permit_milled_this_turn(you())])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
