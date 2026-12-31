// Generated from the card store by `just card header`: notes go below the end marker.
//! Supernatural Stamina {B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to
//! the battlefield tapped under its owner's control."
// End of the generated card header.
// Provisional (unread 6b5650365a93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SupernaturalStamina
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Supernatural Stamina returns a creature killed by Shock")
                .interaction(&[Card::Shock, Card::ChannelerInitiate])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &["Forest", "Forest", "Mountain", "Mountain", "Swamp", "Swamp"],
                )
                .hand(P0, &["Channeler Initiate", "Supernatural Stamina", "Shock"])
                .library(P0, &["Island"; 20])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Channeler Initiate"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Supernatural Stamina"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Shock"),
                    Action::choose(P0, DecisionKind::Target, "Channeler Initiate"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Supernatural Stamina"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Shock"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Channeler Initiate",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Channeler Initiate",
                        token: false,
                        power: 0,
                        toughness: 1,
                    }),
                ]),
        ];
}
