// Generated from the card store by `just card header`: notes go below the end marker.
//! Love on the Battlefield {1}{U}{R}
//! Enchantment
//!
//! Whenever you attack with exactly two creatures, those creatures gain first strike until end of
//! turn, then draw a card. Whenever either of those creatures deals combat damage to a player this
//! combat, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoveOnTheBattlefield
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::exactly(2),
        ))
        .effect(&sequence(&[
            modify(
                Objects::Carried,
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
            delay_with(1, Objects::Carried),
        ])),
        Ability::triggered(
            &Trigger::deals_damage(
                vellum_card::Subject::Carried(Filter::Any),
                vellum_card::Dealing::Combat,
                vellum_card::DealtTo::Player,
            )
            .until(Duration::EndOfCombat),
        )
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1)),
    ])
    .card();
