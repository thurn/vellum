// Generated from the card store by `just card header`: notes go below the end marker.
//! Bastion Protector {2}{W}
//! Creature — Human Soldier, 3/3
//!
//! Commander creatures you control get +2/+2 and have indestructible.
// End of the generated card header.

use crate::prelude::*;

/// "Commander creatures you control": creatures you control that are the cards designated as
/// commanders, whoever owns them. A copy of a commander is not one.
static COMMANDER_CREATURE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Commander,
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::BastionProtector
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(COMMANDER_CREATURE_YOU_CONTROL),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROTECTOR: &str = Card::BastionProtector;
    /// P0's commander, a blue 2/1 for {1}{U}.
    const MINE: &str = Prop::Vanilla;
    /// P1's commander, a white 3/1 flier for {1}{W}{W}.
    const THEIRS: &str = Prop::Flier;

    /// A three-seat Commander game in P0's first main phase, with Bastion Protector and two
    /// Islands on P0's side and each commander in its owner's command zone.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[MINE])
        .command_zone(P1, &[THEIRS])
        .command_zone(P2, &[Prop::GreenCreature])
        .battlefield(P0, &[PROTECTOR, Card::Island, Card::Island])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Plains, Card::Plains])
        .library(P2, &[Card::Forest, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("your commander gets +2/+2 and survives a destroy spell")
            .interaction(&[Card::SnuffOut])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::SnuffOut])
            .actions(&[
                ME.casts(MINE),
                Resolve,
                ME.pt(MINE, 4, 3),
                ME.passes(),
                THEM.casts(Card::SnuffOut),
                THEM.targets(MINE),
                ME.controls(MINE, 1),
                ME.pt(MINE, 4, 3),
            ]),
        POD.titled("another player's commander gets nothing")
            .battlefield(P1, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(MINE),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(THEIRS),
                Resolve,
                THEM.pt(THEIRS, 3, 1),
                ME.pt(MINE, 4, 3),
            ]),
    ];
}
