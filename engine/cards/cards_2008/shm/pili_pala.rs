// Generated from the card store by `just card header`: notes go below the end marker.
//! Pili-Pala {2}
//! Artifact Creature — Scarecrow, 1/1
//!
//! Flying
//! {2}, {Q}: Add one mana of any color. ({Q} is the untap symbol.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiliPala
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of(mana("{2}"), &[CostPart::UNTAP]),
        ManaSet::any_color(1),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Pili-Pala untaps to pay for its mana ability")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[Prop::GreenCreature])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::PiliPala).tapped(),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                ],
            )
            .actions(&[
                ME.casts(Prop::GreenCreature),
                ME.tapped(Card::PiliPala, 0),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Pili-Pala untaps after attacking to add green mana")
            .battlefield(P0, &[Card::PiliPala, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Plains, Prop::GreenCreature])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::PiliPala),
                advance_to(1, TurnStep::PostcombatMain),
                ME.plays(Card::Plains),
                ME.tapped(Card::PiliPala, 1),
                ME.activates(Card::PiliPala, 0),
                ME.chooses_color(Colors::GREEN),
                stack(0),
                ME.mana(ManaColor::Green, 1),
                ME.tapped(Card::PiliPala, 0),
                ME.tapped(Card::Plains, 2),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.tapped(Card::Plains, 3),
            ]),
        Scenario::new("Pili-Pala cannot activate its untap ability while untapped")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::PiliPala, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[Prop::GreenCreature, Card::Plains])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new("Pili-Pala cannot activate its untap ability the turn it enters")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::PiliPala, Prop::GreenCreature, Card::Plains])
            .actions(&[
                ME.casts(Card::PiliPala),
                Resolve,
                ME.controls(Card::PiliPala, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
