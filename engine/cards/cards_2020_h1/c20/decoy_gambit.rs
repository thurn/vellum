// Generated from the card store by `just card header`: notes go below the end marker.
//! Decoy Gambit {2}{U}
//! Instant
//!
//! For each opponent, choose up to one target creature that player controls, then return that
//! creature to its owner's hand unless its controller has you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecoyGambit
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .for_each_opponent(),
        )
        .effect(&Effect::Choice(ChoiceEffect::ControllersMayHaveYouDraw {
            objects: target(),
            otherwise: &return_to_hand(those()),
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECOY: &str = Card::DecoyGambit;
    const NARSET: &str = Card::NarsetParterOfVeils;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one opponent gives the card and the other takes the creature back")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Flier])
            .hand(P0, &[DECOY])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .library(P2, &[Card::Island; 3])
            .actions(&[
                ME.casts(DECOY),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.yes(),
                Player(P2).no(),
                ME.has_cards(Zone::Hand, 1),
                THEM.controls(Prop::Vanilla, 1),
                Player(P2).has(Zone::Hand, Prop::Flier, 1),
            ]),
        Scenario::new("only one opponent can give a card while you may draw one each turn")
            .seats(3)
            .interaction(&[NARSET])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Vanilla, NARSET])
            .battlefield(P2, &[Prop::Flier])
            .hand(P0, &[DECOY])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .library(P2, &[Card::Island; 3])
            .actions(&[
                ME.casts(DECOY),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.yes(),
                ME.has_cards(Zone::Hand, 1),
                THEM.controls(Prop::Vanilla, 1),
                Player(P2).has(Zone::Hand, Prop::Flier, 1),
            ]),
    ];
}
