// Generated from the card store by `just card header`: notes go below the end marker.
//! Su-Chi {4}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature dies, add {C}{C}{C}{C}.
// End of the generated card header.
// Provisional (unread 8901d20e54d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuChi
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(4),
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Su-Chi sacrificed to Sage of Lat-Nam in response to Flame Slash still adds mana",
        )
        .interaction(&[
            Card::AnvilwroughtRaptor,
            Card::FlameSlash,
            Card::SageOfLatNam,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                "Sage of Lat-Nam",
                "Mountain",
                "Mountain",
                "Mountain",
                "Mountain",
                "Mountain",
            ],
        )
        .hand(P0, &["Su-Chi", "Flame Slash", "Anvilwrought Raptor"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Su-Chi"),
            Action::cast(P0, "Flame Slash"),
            Action::choose(P0, DecisionKind::Target, "Sage of Lat-Nam"),
            Action::activate(P0, "Sage of Lat-Nam", 0),
            Action::cast(P0, "Anvilwrought Raptor"),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Anvilwrought Raptor",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Su-Chi"),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Sage of Lat-Nam"),
                count: 1,
            }),
        ]),
        Scenario::new(
            "Su-Chi blinked by Ephemerate still adds mana when Sage of Lat-Nam sacrifices it",
        )
        .interaction(&[
            Card::AnvilwroughtRaptor,
            Card::Ephemerate,
            Card::SageOfLatNam,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &["Su-Chi", "Sage of Lat-Nam", "Plains"])
        .hand(P0, &["Ephemerate", "Anvilwrought Raptor"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Ephemerate"),
            Action::choose(P0, DecisionKind::Target, "Su-Chi"),
            Action::pass(P0),
            Action::activate(P0, "Sage of Lat-Nam", 0),
            Action::cast(P0, "Anvilwrought Raptor"),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Anvilwrought Raptor",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Su-Chi"),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: "Sage of Lat-Nam",
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: "Sage of Lat-Nam",
                count: 0,
            }),
        ]),
    ];
}
