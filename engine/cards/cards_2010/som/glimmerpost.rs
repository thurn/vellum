// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmerpost
//! Land — Locus
//!
//! When this land enters, you gain 1 life for each Locus on the battlefield.
//! {T}: Add {C}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glimmerpost
    .abilities(&[
        when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Locus))),
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Glimmerpost counts each player's Loci")
        .battlefield(P1, &[Card::Trenchpost])
        .hand(P0, &[Card::Glimmerpost])
        .interaction(&[Card::Trenchpost])
        .actions(&[
            ME.plays(Card::Glimmerpost),
            Resolve,
            ME.life(22),
            THEM.life(20),
        ])];
}
