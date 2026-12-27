// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Fury {4}{R}
//! Instant
//!
//! Chandra's Fury deals 4 damage to target player or planeswalker and 1 damage to each creature
//! that player or that planeswalker's controller controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Each creature that player or that planeswalker's controller controls", in two halves: a player
/// target has no controller and a planeswalker target is no player, so one half names nobody.
const THEIRS: Objects = creatures_of(&Players::Target(SpecIx::new(0)));
const ITS_CONTROLLERS: Objects =
    creatures_of(&Players::ControllerOf(Objects::Target(SpecIx::new(0))));

const fn creatures_of(players: &'static Players) -> Objects {
    Objects::InZoneOf {
        zone: Zone::Battlefield,
        players,
        filter: Filter::Types(Types::CREATURE),
    }
}

pub static CARD: CardDef = Printed::ChandrasFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(4)),
                (Recipients::Permanents(THEIRS), Amount::Fixed(1)),
                (Recipients::Permanents(ITS_CONTROLLERS), Amount::Fixed(1)),
            ],
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FURY: &str = Card::ChandrasFury;

    pub const SCENARIOS: &[Scenario] = &[
        // A targeted planeswalker takes 4 and only its controller's creatures take 1.
        Scenario::new("Chandra's Fury on a planeswalker damages its controller's creatures")
            .interaction(&[Card::JaceMemoryAdept])
            .hand(P0, &[FURY])
            .battlefield(P0, &[Card::Mountain; 5])
            // Tapped, so it offers no attack before the cast.
            .permanents(P0, &[Permanent::new(Prop::Flier).tapped()])
            .battlefield(P1, &[Card::JaceMemoryAdept, Prop::Vanilla])
            .actions(&[
                ME.casts(FURY),
                ME.targets(Card::JaceMemoryAdept),
                Resolve,
                THEM.has(Zone::Graveyard, Card::JaceMemoryAdept, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
                THEM.life(20),
            ]),
    ];
}
