// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudpost
//! Land — Locus
//!
//! This land enters tapped.
//! {T}: Add {C} for each Locus on the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudpost
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Count(&permanents(Filter::Subtype(Subtype::Locus))),
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cloudpost enters tapped")
            .hand(P0, &[Card::Cloudpost])
            .actions(&[ME.plays(Card::Cloudpost), ME.tapped(Card::Cloudpost, 1)]),
        // Only three mana from Cloudpost and one from Plains pay {3}{W}.
        Scenario::new("Cloudpost adds mana for each player's Loci")
            .battlefield(P0, &[Card::Cloudpost, Card::Plains])
            .battlefield(P1, &[Card::Cloudpost, Card::Cloudpost])
            .hand(P0, &[Prop::Shielded])
            .actions(&[
                ME.casts(Prop::Shielded),
                Resolve,
                ME.controls(Prop::Shielded, 1),
            ]),
    ];
}
