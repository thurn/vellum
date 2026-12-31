// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Thirst {4}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to
//! the number of Curses attached to them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CURSES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Curse),
    Filter::AttachedToPlayer(&Players::Enchanted),
]));

pub static CARD: CardDef = Printed::CurseOfThirst
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(Players::Enchanted),
                amount: Amount::Count(&THEIR_CURSES),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testcurseofthirst2")
        .titled("Curse of Thirst counts the other Curse on the player")
        .interaction(&["Curse of Bloodletting"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Mountain", "Mountain", "Mountain",
                "Mountain", "Mountain",
            ],
        )
        .hand(P0, &["Curse of Thirst", "Curse of Bloodletting"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Curse of Bloodletting"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::pass(P0),
            Action::cast(P0, "Curse of Thirst"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Draw,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 16,
            }),
        ])];
}
