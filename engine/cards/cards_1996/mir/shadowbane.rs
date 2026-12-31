// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowbane {1}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you and/or creatures you control this
//! turn, prevent that damage. If damage from a black source is prevented this way, you gain that
//! much life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shadowbane
    .abilities(&[Ability::spell().effect(&prevent_next_time_to_yours(
        Filter::All(&[creature(), yours()]),
        Colors::BLACK,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PESTILENCE: &str = Card::Pestilence;
    const BEARS: &str = Card::GrizzlyBears;
    const PLAINS: &[&str] = &[Card::Plains, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        // 1 damage to you and to each of two creatures, all from one black source at one time.
        Scenario::new("a black source's damage to you and your creatures is one gain of life")
            .interaction(&[PESTILENCE])
            .battlefield(P0, &[Card::Plains, Card::Plains, BEARS, BEARS])
            .hand(P0, &[Card::Shadowbane])
            .battlefield(P1, &[PESTILENCE, Card::Swamp])
            .actions(&[
                ME.passes(),
                THEM.activates(PESTILENCE, 1),
                ME.casts(Card::Shadowbane),
                Resolve,
                ME.picks(PESTILENCE),
                Resolve,
                ME.life(23),
                THEM.life(19),
            ]),
        Scenario::new("a red source's damage is prevented and gains no life")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, PLAINS)
            .hand(P0, &[Card::Shadowbane])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                ME.casts(Card::Shadowbane),
                Resolve,
                ME.picks(Card::LightningBolt),
                Resolve,
                ME.life(20),
            ]),
        Scenario::new("Shadowbane gains life from a black spell it prevents")
            .interaction(&["Agonizing Syphon"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Plains", "Plains"])
            .hand(P0, &["Shadowbane"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Swamp", "Swamp", "Swamp", "Swamp"])
            .hand(P1, &["Agonizing Syphon"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P1, "Agonizing Syphon"),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P0, "Shadowbane"),
                Action::choose(P0, DecisionKind::ChooseObject, "Agonizing Syphon"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 23,
                }),
            ]),
    ];
}
