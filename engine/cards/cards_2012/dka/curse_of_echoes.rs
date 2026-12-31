// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Echoes {4}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player casts an instant or sorcery spell, each other player may copy that
//! spell and may choose new targets for the copy they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfEchoes
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::casts(Players::Enchanted, instant_or_sorcery())).effect(
            &for_each_player(
                Players::EachOther(&Players::Enchanted),
                &may(
                    that_player(),
                    &Effect::CopySpell {
                        spells: Objects::TriggeredOn,
                        count: Amount::Fixed(1),
                        except: None,
                        new_targets: true,
                        controller: Players::ThatPlayer,
                    },
                ),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testcurseofechoes")
        .titled("Curse of Echoes lets its controller copy the cursed player's draw spell")
        .interaction(&["Jace's Ingenuity"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Island", "Island", "Island", "Island", "Island"])
        .hand(P0, &["Curse of Echoes"])
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Island", "Island", "Island", "Island", "Island"])
        .hand(P1, &["Jace's Ingenuity"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::pass(P1),
            Action::pass(P1),
            Action::cast(P0, "Curse of Echoes"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::cast(P1, "Jace's Ingenuity"),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 3,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: None,
                count: 3,
            }),
        ])];
}
