// Generated from the card store by `just card header`: notes go below the end marker.
//! Harm's Way {W}
//! Instant
//!
//! The next 2 damage that a source of your choice would deal to you and/or permanents you control
//! this turn is dealt to any target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmsWay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const FANATIC: &str = Card::MoggFanatic;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bolt deals the other 1 damage as it would have.
        Scenario::new("Two of a chosen Lightning Bolt's damage is dealt to its controller")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                ME.life(19),
                THEM.life(18),
            ]),
        Scenario::new("An attacker's combat damage is dealt in part to another creature")
            .interaction(&[GIANT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[GIANT, BEARS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(Card::HarmsWay),
                ME.targets(BEARS),
                Resolve,
                ME.picks(GIANT),
                THEM.attacks_with(GIANT),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
                THEM.controls(GIANT, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        // The first hit leaves 1 of the redirection for the second.
        Scenario::new("One damage at a time uses up the redirection in two hits")
            .interaction(&[Card::FencingAce])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::FencingAce])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::FencingAce),
                THEM.attacks_with(Card::FencingAce),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(18),
            ]),
        // Pyroclasm deals 4 damage to P0's creatures in all, and 2 of it is redirected.
        Scenario::new("Damage to two creatures at once is redirected only up to two in all")
            .interaction(&[Card::Pyroclasm])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains, BEARS, BEARS])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Pyroclasm])
            .actions(&[
                THEM.casts(Card::Pyroclasm),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Pyroclasm),
                Resolve,
                ME.chooses_number(2),
                ME.controls(BEARS, 1),
                THEM.life(18),
            ]),
        // "If you like, you can choose to redirect 1 damage that would be dealt by the chosen source
        // to each of two different recipients."
        Scenario::new("One damage to each of two creatures is redirected")
            .interaction(&[Card::Pyroclasm])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains, BEARS, Card::RuneclawBear])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Pyroclasm])
            .actions(&[
                THEM.casts(Card::Pyroclasm),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Pyroclasm),
                Resolve,
                ME.chooses_number(1),
                ME.controls(BEARS, 1),
                ME.controls(Card::RuneclawBear, 1),
                THEM.life(18),
            ]),
        // Damage that can't be redirected is dealt to its original recipient.
        Scenario::new("The damage is not redirected once the target has left the battlefield")
            .interaction(&[BOLT, FANATIC])
            .battlefield(P0, &[Card::Plains, Card::Mountain])
            .hand(P0, &[Card::HarmsWay, BOLT])
            .battlefield(P1, &[FANATIC, BEARS])
            .actions(&[
                ME.casts(Card::HarmsWay),
                ME.targets(BEARS),
                Resolve,
                ME.picks(FANATIC),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                ME.passes(),
                THEM.activates(FANATIC, 0),
                THEM.targets_player(ME),
                ME.life(19),
                THEM.life(20),
            ]),
        // It prevents nothing, so "damage can't be prevented" doesn't stop it.
        Scenario::new("Damage that can't be prevented is redirected")
            .interaction(&[Card::Shock, Card::SpiderPunk])
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::Mountain, Card::SpiderPunk])
            .hand(P1, &[Card::Shock])
            .actions(&[
                ME.passes(),
                THEM.casts(Card::Shock),
                THEM.targets_player(ME),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Shock),
                Resolve,
                ME.life(20),
                THEM.life(18),
            ]),
        // The Fanatic was chosen as a spell, and was sacrificed to deal its damage.
        Scenario::new("A permanent spell chosen as the source is followed to the battlefield")
            .interaction(&[FANATIC])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Card::HarmsWay])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[FANATIC])
            .actions(&[
                THEM.casts(FANATIC),
                ME.casts(Card::HarmsWay),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(FANATIC),
                Resolve,
                THEM.activates(FANATIC, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.life(20),
                THEM.life(19),
            ]),
        Scenario::new("Wild Slash's damage cannot be redirected by Harm's Way")
            .interaction(&[
                Card::WildSlash,
                Card::SerraAngel,
                Card::SilvercoatLion,
                Card::BirdsOfParadise,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Mountain, Card::SerraAngel, Card::SilvercoatLion],
            )
            .hand(P0, &[Card::WildSlash])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Plains, Card::BirdsOfParadise])
            .hand(P1, &[Card::HarmsWay])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::WildSlash),
                Action::choose(P0, DecisionKind::Target, Card::BirdsOfParadise),
                Action::cast(P1, Card::HarmsWay),
                Action::choose(P1, DecisionKind::Target, Card::SilvercoatLion),
                Action::choose(P1, DecisionKind::ChooseObject, Card::WildSlash),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::WildSlash),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::HarmsWay),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::BirdsOfParadise,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];
}
