// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoo Escapees {1}{G}
//! Creature — Boar Rhino, 2/2
//!
//! When this creature leaves the battlefield, create a Mutagen token. (It's an artifact with "{1},
//! {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::ZooEscapees
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &MUTAGEN, 1))])
    .card()
    .creating(&[&MUTAGEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::MUTAGEN_TOKEN;

    const ESCAPEES: &str = Card::ZooEscapees;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zoo Escapees' Mutagen puts a +1/+1 counter on a creature")
            .permanents(P0, &[Permanent::token(MUTAGEN_TOKEN)])
            .battlefield(P0, &[Card::Forest, Card::Forest, ESCAPEES])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(MUTAGEN_TOKEN, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(MUTAGEN_TOKEN, 0),
                ME.tapped(Card::Forest, 1),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(ESCAPEES, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("A Mutagen is activated only as a sorcery")
            .permanents(P0, &[Permanent::token(MUTAGEN_TOKEN)])
            .battlefield(P0, &[Card::Plains, Card::Forest, ESCAPEES])
            .hand(P0, &[Prop::Regeneration])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        Scenario::new("A tapped Mutagen cannot be activated")
            .permanents(P0, &[Permanent::token(MUTAGEN_TOKEN).tapped()])
            .battlefield(P0, &[Card::Forest, ESCAPEES])
            .hand(P0, &[Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
