// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of Depravity {3}{B}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! At the beginning of each opponent's end step, that player chooses up to two creatures they
//! control, then sacrifices the rest.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchfiendOfDepravity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachOpponent)).effect(
            &keep_up_to_sacrifice_rest(that_player(), Filter::Types(Types::CREATURE), 2),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEMON: &str = Card::ArchfiendOfDepravity;

    pub const SCENARIOS: &[Scenario] = &[
        // A token is kept like any permanent, and the creature not chosen is sacrificed.
        // Lands are neither offered nor sacrificed, and the Demon's controller keeps theirs.
        Scenario::new("The opponent keeps a token and one creature at their end step")
            .interaction(&[Card::RaiseTheAlarm])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DEMON, Prop::Vanilla])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).sick(),
                    Permanent::new(Prop::Flier).sick(),
                    Permanent::token("Soldier Token").sick(),
                ],
            )
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Island, Card::RaiseTheAlarm])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::End),
                Resolve,
                THEM.picks_up_to("Soldier Token"),
                THEM.picks_up_to(Prop::Vanilla),
                THEM.controls("Soldier Token", 1),
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 0),
                THEM.controls(Card::Island, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        // With one creature the player may still submit none, and then it is sacrificed.
        Scenario::new("The opponent may keep no creature at all")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DEMON])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).sick()])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::End),
                Resolve,
                THEM.answers(DecisionKind::ChooseUpTo, Pick::Done),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Card::Island, 1),
            ]),
        // Alexios can't be sacrificed, so it stays although it is not one of those kept. It
        // goes to the opponent in their upkeep, and can't attack its owner.
        Scenario::new("A creature that can't be sacrificed stays beside the two kept")
            .interaction(&[Card::AlexiosDeimosOfKosmos])
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[DEMON, Card::AlexiosDeimosOfKosmos])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier, Prop::GreenCreature])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::End),
                Resolve,
                THEM.picks_up_to(Prop::Vanilla),
                THEM.picks_up_to(Prop::Flier),
                ME.has(Zone::Battlefield, Card::AlexiosDeimosOfKosmos, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
                THEM.has(Zone::Battlefield, Prop::Flier, 1),
            ]),
        // Only the player whose end step it is chooses and sacrifices.
        Scenario::new("The third player's end step leaves the second player's creatures")
            .seats(3)
            .at(3, P2, TurnStep::PrecombatMain)
            .battlefield(P0, &[DEMON])
            .permanents(P1, &[Permanent::new(Prop::Flier).sick()])
            .permanents(P2, &[Permanent::new(Prop::Vanilla).sick()])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .library(P2, &[Card::Island; 2])
            .actions(&[
                advance_to(3, TurnStep::End),
                Resolve,
                Player(P2).answers(DecisionKind::ChooseUpTo, Pick::Done),
                Player(P2).controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
    ];
}
