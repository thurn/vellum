// Generated from the card store by `just card header`: notes go below the end marker.
//! Plateau
//! Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plateau
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAND: &str = Card::Plateau;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Plateau pays for white and red spells")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[LAND, LAND])
            .hand(P0, &[Prop::Artifact, Card::LightningBolt])
            .actions(&[
                ME.has_subtype(LAND, Subtype::Plains, true),
                ME.has_subtype(LAND, Subtype::Mountain, true),
                ME.casts(Prop::Artifact),
                Resolve,
                ME.controls(Prop::Artifact, 1),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Wasteland can destroy Plateau")
            .interaction(&[Card::Wasteland])
            .battlefield(P0, &[Card::Wasteland])
            .battlefield(P1, &[LAND, Card::Plains])
            .actions(&[
                ME.activates(Card::Wasteland, 1),
                ME.targets(LAND),
                Resolve,
                THEM.has(Zone::Graveyard, LAND, 1),
                THEM.controls(Card::Plains, 1),
            ]),
        Scenario::new("Blood Moon takes away Plateau's Plains subtype")
            .interaction(&[Card::BloodMoon])
            .battlefield(P0, &[LAND])
            .battlefield(P1, &[Card::BloodMoon])
            .hand(P0, &[Card::Plains, Prop::Artifact])
            .actions(&[
                ME.has_subtype(LAND, Subtype::Plains, false),
                ME.has_subtype(LAND, Subtype::Mountain, true),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        Scenario::new("Last Breath's controller, not the Act of Treason thief, gains the life")
            .interaction(&["Act of Treason", "Last Breath"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Plateau", "Plateau", "Plateau", "Plateau", "Plateau"])
            .hand(P0, &["Last Breath", "Act of Treason"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Wind Drake"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Act of Treason"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Last Breath"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Last Breath"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Wind Drake"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];
}
