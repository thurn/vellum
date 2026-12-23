// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Beacon
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Put your commander into your hand from the command zone.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandBeacon
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice()).effect(&PUT_YOUR_COMMANDER_INTO_YOUR_HAND),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEACON: &str = Card::CommandBeacon;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::Flier;
    /// P0's second commander, in the scenario of two.
    const OTHER: &str = Prop::GreenCreature;

    /// A three-seat Commander game in P0's first main phase, with Command Beacon on P0's side
    /// and each commander in its owner's command zone.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[MINE])
        .command_zone(P1, &[THEIRS])
        .command_zone(P2, &[Prop::GreenCreature])
        .battlefield(P0, &[BEACON]);

    pub const SCENARIOS: &[Scenario] = &[
        // The commander's owner may put it back into the command zone instead (CR 903.9b), and
        // declines, so it goes to their hand. The other players' commanders stay.
        POD.titled("Command Beacon puts only your commander into your hand")
            .actions(&[
                ME.activates(BEACON, 1),
                ME.no(),
                ME.has(Zone::Graveyard, BEACON, 1),
                ME.has(Zone::Hand, MINE, 1),
                ME.has(Zone::Command, MINE, 0),
                THEM.has(Zone::Command, THEIRS, 1),
            ]),
        POD.titled("the owner may keep the commander in the command zone")
            .actions(&[
                ME.activates(BEACON, 1),
                ME.yes(),
                ME.has(Zone::Hand, MINE, 0),
                ME.has(Zone::Command, MINE, 1),
            ]),
        // CR 702.124e: "If an effect causes you to perform an action on your commander and it
        // could affect both, you choose which it refers to at the time the effect is applied."
        POD.titled("the owner of two commanders chooses which one Command Beacon takes")
            .command_zone(P0, &[MINE, OTHER])
            .actions(&[
                ME.activates(BEACON, 1),
                ME.chooses(DecisionKind::ChooseObject, OTHER),
                ME.no(),
                ME.has(Zone::Hand, OTHER, 1),
                ME.has(Zone::Command, OTHER, 0),
                ME.has(Zone::Command, MINE, 1),
            ]),
        // With Islands to cast the commander, P0 holds priority, and the tapped Beacon offers
        // nothing.
        Scenario::new("a tapped Command Beacon cannot be activated")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[MINE])
            .command_zone(P1, &[THEIRS])
            .command_zone(P2, &[Prop::GreenCreature])
            .battlefield(P0, &[Card::Island, Card::Island])
            .permanents(P0, &[Permanent::new(BEACON).tapped()])
            .actions(&[ME.can_activate(BEACON, false)]),
    ];
}
