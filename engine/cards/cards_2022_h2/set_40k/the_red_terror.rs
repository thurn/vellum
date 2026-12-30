// Generated from the card store by `just card header`: notes go below the end marker.
//! The Red Terror {3}{R}
//! Legendary Creature — Tyranid, 4/3
//!
//! Advanced Species — Whenever a red source you control deals damage to one or more permanents
//! and/or players, put a +1/+1 counter on The Red Terror.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::TheRedTerror
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::All(&[Filter::Colors(Colors::RED), yours()])),
        Dealing::Any,
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Advanced Species")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TERROR: &str = Card::TheRedTerror;
    const ONE_EACH: &str = Card::EndTheFestivities;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one red spell that damages a player and two creatures triggers once")
            .interaction(&[ONE_EACH])
            .battlefield(P0, &[TERROR, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .hand(P0, &[ONE_EACH])
            .actions(&[
                ME.casts(ONE_EACH),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.pt(TERROR, 5, 4),
            ]),
        Scenario::new("a red spell that deals 1 damage in all triggers the Red Terror")
            .interaction(&[Card::Geistflame])
            .battlefield(P0, &[TERROR, Card::Mountain])
            .hand(P0, &[Card::Geistflame])
            .actions(&[
                ME.casts(Card::Geistflame),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.pt(TERROR, 5, 4),
            ]),
    ];
}
