// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Appeasement {3}{B}{R}{G}
//! Enchantment
//!
//! Skip your draw step.
//! Whenever you sacrifice a creature, you may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonAppeasement
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
