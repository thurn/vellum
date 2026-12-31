// Generated from the card store by `just card header`: notes go below the end marker.
//! Witchbane Orb {4}
//! Artifact
//!
//! When this artifact enters, destroy all Curses attached to you.
//! You have hexproof. (You can't be the target of spells or abilities your opponents control,
//! including Aura spells.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchbaneOrb
    .abilities(&[
        when_enters(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Curse),
            Filter::AttachedToPlayer(&Players::You),
        ])))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("witchbaneorbdestroyscursesonetb")
        .titled("Witchbane Orb destroys the Curses on its controller as it enters")
        .interaction(&["Curse of Shallow Graves"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Swamp", "Swamp", "Swamp"])
        .hand(P0, &["Curse of Shallow Graves"])
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Wastes", "Wastes", "Wastes", "Wastes"])
        .hand(P1, &["Witchbane Orb"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Curse of Shallow Graves"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::cast(P1, "Witchbane Orb"),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Witchbane Orb",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Curse of Shallow Graves"),
                count: 1,
            }),
        ])];
}
