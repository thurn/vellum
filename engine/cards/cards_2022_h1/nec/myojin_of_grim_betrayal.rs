// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Grim Betrayal {5}{B}{B}{B}
//! Legendary Creature — Spirit, 5/2
//!
//! Myojin of Grim Betrayal enters with an indestructible counter on it if you cast it from your
//! hand.
//! Remove an indestructible counter from Myojin of Grim Betrayal: Put onto the battlefield under
//! your control all creature cards in all graveyards that were put there from anywhere this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyojinOfGrimBetrayal
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::Indestructible,
        )]))
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn { from: None },
                ]),
            },
            you(),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MYOJIN: &str = Card::MyojinOfGrimBetrayal;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Myojin returns the creatures that died or were milled this turn")
            .interaction(&[Card::ThoughtScour, Card::Shock])
            .battlefield(P0, &[Prop::Vanilla, Card::Island, Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(MYOJIN).counters(CounterKind::Indestructible, 1)],
            )
            .graveyard(P1, &[Prop::Flier])
            .library(P1, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .hand(P0, &[Card::ThoughtScour, Card::Shock])
            .actions(&[
                ME.casts(Card::ThoughtScour),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::Shock),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(MYOJIN, 1),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.counters(MYOJIN, CounterKind::Indestructible, 0),
            ]),
        Scenario::new("Myojin enters with its counter when it was cast from a hand")
            .battlefield(P0, &[Card::Swamp; 8])
            .hand(P0, &[MYOJIN])
            .actions(&[
                ME.casts(MYOJIN),
                Resolve,
                ME.counters(MYOJIN, CounterKind::Indestructible, 1),
            ]),
        // All graveyards are those of every player, and each creature is put under the control of
        // the player who activated the ability.
        Scenario::new("Myojin returns creatures from the graveyards of all three players")
            .interaction(&[Card::ThoughtScour])
            .seats(3)
            .battlefield(P0, &[Card::Island, Card::Island])
            .permanents(
                P0,
                &[Permanent::new(MYOJIN).counters(CounterKind::Indestructible, 1)],
            )
            .library(P0, &[Prop::Flier, Prop::Flier, Prop::Flier])
            .library(P1, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .library(P2, &[Prop::Vanilla, Prop::Vanilla, Card::Forest])
            .graveyard(P2, &[Prop::Flier])
            .hand(P0, &[Card::ThoughtScour, Card::ThoughtScour])
            .actions(&[
                ME.casts(Card::ThoughtScour),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::ThoughtScour),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.activates(MYOJIN, 1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 2),
                Player(P2).has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
