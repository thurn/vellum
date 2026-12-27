// Generated from the card store by `just card header`: notes go below the end marker.
//! Aid from the Cowl {3}{G}{G}
//! Enchantment
//!
//! Revolt — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, reveal the top card of your library. If it's a permanent card, you may put it
//! onto the battlefield. Otherwise, you may put it on the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AidFromTheCowl
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .revolt()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                    &may(you(), &put_onto_battlefield(&onto_battlefield(those()))),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &may(
                        you(),
                        &put_into_library(top_of_library(&you(), 1), LibraryPosition::Bottom),
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aid from the Cowl bottoms a revealed nonpermanent")
            .battlefield(P0, &[Card::AidFromTheCowl, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Prop::Sorcery, Card::Plains])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("Aid from the Cowl keeps a declined nonpermanent on top")
            .battlefield(P0, &[Card::AidFromTheCowl, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Prop::Sorcery, Card::Plains])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.no(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Prop::Sorcery, 1),
            ]),
        Scenario::new("Aid from the Cowl puts a revealed permanent onto the battlefield")
            .battlefield(P0, &[Card::AidFromTheCowl, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Card::Forest, Card::Plains])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.controls(Card::Forest, 1),
            ]),
        Scenario::new("Aid from the Cowl offers the bottom to a declined permanent")
            .battlefield(P0, &[Card::AidFromTheCowl, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Card::Forest, Card::Plains])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.no(),
                ME.yes(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("Aid from the Cowl keeps the card on top when both are declined")
            .battlefield(P0, &[Card::AidFromTheCowl, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Card::Forest, Card::Plains])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.no(),
                ME.no(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
