// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Shadow {B}
//! Creature — Avatar, 13/13
//!
//! This creature gets -X/-X, where X is your life total.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsShadow
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::minus_pt_by(
            &Amount::Life(Players::You),
            &Amount::Life(Players::You),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Death's Shadow dies to state-based actions when cast at 20 life")
            .hand(P0, &[Card::DeathsShadow])
            .battlefield(P0, &[Card::Swamp])
            .actions(&[
                ME.casts(Card::DeathsShadow),
                Resolve,
                ME.controls(Card::DeathsShadow, 0),
                ME.has(Zone::Graveyard, Card::DeathsShadow, 1),
            ]),
        Scenario::new("Death's Shadow enters as a 6/6 at 7 life")
            .life(P0, 7)
            .hand(P0, &[Card::DeathsShadow])
            .battlefield(P0, &[Card::Swamp])
            .actions(&[
                ME.casts(Card::DeathsShadow),
                Resolve,
                ME.life(7),
                ME.pt(Card::DeathsShadow, 6, 6),
            ]),
        Scenario::new("Death's Shadow grows as its controller loses life")
            .life(P0, 10)
            .permanents(P0, &[Permanent::new(Card::DeathsShadow).tapped()])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.pt(Card::DeathsShadow, 3, 3),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(5),
                ME.pt(Card::DeathsShadow, 8, 8),
            ]),
        Scenario::new("Death's Shadow dies when its controller gains life to 13")
            .life(P0, 10)
            .hand(P0, &[Prop::Sorcery])
            .battlefield(P0, &[Card::DeathsShadow, Card::Plains, Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.life(13),
                ME.controls(Card::DeathsShadow, 0),
                ME.has(Zone::Graveyard, Card::DeathsShadow, 1),
            ]),
        Scenario::new("Death's Shadow is 13/13 in the graveyard")
            .life(P0, 10)
            .graveyard(P0, &[Card::DeathsShadow])
            .actions(&[ME.pt_in(Zone::Graveyard, Card::DeathsShadow, 13, 13)]),
    ];
}
