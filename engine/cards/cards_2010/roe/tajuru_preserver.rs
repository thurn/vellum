// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Preserver {1}{G}
//! Creature — Elf Shaman, 2/1
//!
//! Spells and abilities your opponents control can't cause you to sacrifice permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TajuruPreserver
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantCauseSacrifice,
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tajuru Preserver stops an opponent's annihilator")
            .interaction(&[Card::ArtisanOfKozilek])
            .battlefield(P0, &[Card::ArtisanOfKozilek])
            .battlefield(P1, &[Card::TajuruPreserver, Prop::Flier])
            .actions(&[
                ME.attacks_with(Card::ArtisanOfKozilek),
                Resolve,
                THEM.controls(Card::TajuruPreserver, 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        // "Each player sacrifices" still makes the caster sacrifice.
        Scenario::new("Tajuru Preserver keeps its controller's creature from Innocent Blood")
            .interaction(&[Card::InnocentBlood])
            .battlefield(P0, &[Card::Swamp, Prop::Flier])
            .hand(P0, &[Card::InnocentBlood])
            .battlefield(P1, &[Card::TajuruPreserver])
            .actions(&[
                ME.casts(Card::InnocentBlood),
                Resolve,
                ME.controls(Prop::Flier, 0),
                THEM.controls(Card::TajuruPreserver, 1),
            ]),
        Scenario::new("Tajuru Preserver doesn't stop its controller's own Innocent Blood")
            .interaction(&[Card::InnocentBlood])
            .battlefield(P0, &[Card::Swamp, Card::TajuruPreserver])
            .hand(P0, &[Card::InnocentBlood])
            .actions(&[
                ME.casts(Card::InnocentBlood),
                Resolve,
                ME.controls(Card::TajuruPreserver, 0),
            ]),
        Scenario::new("Tajuru Preserver can be sacrificed to pay its controller's cost")
            .interaction(&[Card::VisceraSeer])
            .battlefield(P0, &[Card::VisceraSeer, Card::TajuruPreserver])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.activates(Card::VisceraSeer, 0),
                ME.picks(Card::TajuruPreserver),
                ME.controls(Card::TajuruPreserver, 0),
                ME.controls(Card::VisceraSeer, 1),
            ]),
    ];
}
