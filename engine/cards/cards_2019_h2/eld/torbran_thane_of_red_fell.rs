// Generated from the card store by `just card header`: notes go below the end marker.
//! Torbran, Thane of Red Fell {1}{R}{R}{R}
//! Legendary Creature — Dwarf Noble, 2/4
//!
//! If a red source you control would deal damage to an opponent or a permanent an opponent
//! controls, it deals that much damage plus 2 instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorbranThaneOfRedFell
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::RED)]),
            to: Some(Recipients::Both(
                Players::EachOpponent,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::EachOpponent),
                },
            )),
            combat: None,
        },
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TORBRAN: &str = Card::TorbranThaneOfRedFell;
    const BOLT: &str = Card::LightningBolt;
    const FURNACE: &str = Card::FurnaceOfRath;
    const MENDING: &str = Card::MendingHands;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Torbran adds 2 to Lightning Bolt targeting an opponent")
            .interaction(&[BOLT])
            .battlefield(P0, &[TORBRAN, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(15),
            ]),
        Scenario::new("Torbran does not add 2 to Lightning Bolt targeting your own creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[TORBRAN, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(TORBRAN),
                Resolve,
                ME.controls(TORBRAN, 1),
            ]),
        Scenario::new("Torbran does not add 2 to an opponent's red source")
            .interaction(&[BOLT])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TORBRAN])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
        Scenario::new("Torbran adds 2 to each target of divided damage from Fire")
            .interaction(&[Card::FireIce])
            .battlefield(P0, &[TORBRAN, Card::Mountain, Card::Island])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[Card::FireIce])
            .actions(&[
                ME.casts(Card::FireIce),
                ME.target_count(2),
                ME.targets(Prop::GreenWhiteCreature),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.life(17),
            ]),
        Scenario::new("Torbran adds 2 to each blocker assigned combat damage")
            .battlefield(P0, &[TORBRAN])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TORBRAN),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                ME.answers(DecisionKind::DamageDivision, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("A red creature with 0 power deals no combat damage under Torbran")
            .interaction(&[Card::WallOfStone])
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[TORBRAN, Card::WallOfStone])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Torbran does not add 2 to a nonred source")
            .battlefield(P0, &[TORBRAN, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("With Furnace of Rath, opponent applying Torbran first deals 10")
            .interaction(&[BOLT, FURNACE])
            .battlefield(P0, &[TORBRAN, FURNACE, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(TORBRAN),
                THEM.life(10),
            ]),
        Scenario::new("With Furnace of Rath, opponent applying Furnace first deals 8")
            .interaction(&[BOLT, FURNACE])
            .battlefield(P0, &[TORBRAN, FURNACE, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(FURNACE),
                THEM.life(12),
            ]),
        Scenario::new("If all damage is prevented first, Torbran adds nothing")
            .interaction(&[BOLT, MENDING])
            .battlefield(P0, &[TORBRAN, Card::Mountain])
            .battlefield(P1, &[Card::Plains])
            .hand(P0, &[BOLT])
            .hand(P1, &[MENDING])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(MENDING),
                THEM.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.picks(MENDING),
                THEM.life(20),
            ]),
    ];
}
