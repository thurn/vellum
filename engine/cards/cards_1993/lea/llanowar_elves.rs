// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Elves {G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarElves
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELF: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Llanowar Elves pays for a spell on its controller's next turn")
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[ELF, ELF, Prop::GreenCreature])
            .actions(&[
                ME.casts(ELF),
                Resolve,
                ME.controls(ELF, 1),
                ME.tapped(ELF, 0),
                // The Forest paid for the first Elf. The second could be cast only if the new Elf could tap.
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: ELF,
                    available: false,
                }),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.tapped(ELF, 1),
            ]),
        Scenario::new("Voja counts each Elf as it attacks")
            .interaction(&["Voja, Jaws of the Conclave"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Voja, Jaws of the Conclave",
                    "Llanowar Elves",
                    "Llanowar Elves",
                ],
            )
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, "Voja, Jaws of the Conclave"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Voja, Jaws of the Conclave",
                    token: false,
                    power: 7,
                    toughness: 7,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
