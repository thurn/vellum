// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of the Goblin {1}{R}
//! Enchantment
//!
//! Unreliable Visions — At the beginning of your first main phase, discard a card. If you do, draw
//! a card.
//! Undying Vengeance — Whenever you play a land or cast a spell from anywhere other than your hand,
//! this enchantment deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfTheGoblin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
        ),
        Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::OUTSIDE_HAND))
            .effect(&deal_damage_to(each_opponent(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Shadow of the Goblin sees a land and a spell that Glarb plays from the library",
    )
    .interaction(&[Card::GlarbCalamitysAugur, Card::MisthollowGriffin])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[
            Card::ShadowOfTheGoblin,
            Card::GlarbCalamitysAugur,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .library(
        P0,
        &[
            Card::Island,
            Card::MisthollowGriffin,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::PlayLand {
            player: P0,
            card: Card::Island,
        },
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::MisthollowGriffin),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Life {
            player: P1,
            life: 18,
        }),
    ])];
}
