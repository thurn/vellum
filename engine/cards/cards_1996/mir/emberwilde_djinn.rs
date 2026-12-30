// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberwilde Djinn {2}{R}{R}
//! Creature — Djinn, 5/4
//!
//! Flying
//! At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player
//! does, they gain control of this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PRICE: [Cost; 2] = [Cost::mana(mana("{R}{R}")), Cost::part(&CostPart::Life(2))];

pub static CARD: CardDef = Printed::EmberwildeDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may_pay_cost(that_player(), Cost::of_parts(&[CostPart::OneOf(&PRICE)])),
                if_then(
                    Condition::Did,
                    &modify(
                        this(),
                        &[Modification::ControlBy(&Players::ThatPlayer)],
                        Duration::Indefinite,
                    ),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
