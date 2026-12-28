// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Beam {4}{R}
//! Instant
//!
//! Radiance — Cleansing Beam deals 2 damage to target creature and each other creature that shares
//! a color with it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::CleansingBeam
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(RADIANCE),
            amount: Amount::Fixed(2),
        })])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// A green and white target, a creature of each of its colors and one of neither.
    const fn two_colors(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::SavannahLions,
                ],
            )
            .battlefield(
                P1,
                &[Card::Watchwolf, Card::GrizzlyBears, Card::RagingGoblin],
            )
            .hand(P0, &[Card::CleansingBeam])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // CR 105.2: a creature shares a color with one that has any of its colors, whoever
        // controls it.
        two_colors("Cleansing Beam hits every creature that shares either color with its target")
            .actions(&[
                ME.casts(Card::CleansingBeam),
                ME.targets(Card::Watchwolf),
                Resolve,
                ME.controls(Card::SavannahLions, 0),
                THEM.controls(Card::GrizzlyBears, 0),
                THEM.controls(Card::Watchwolf, 1),
                THEM.controls(Card::RagingGoblin, 1),
            ]),
        // A colorless creature shares a color with nothing, not even another colorless one.
        Scenario::new("Cleansing Beam at a colorless creature hits only that creature")
            .battlefield(P0, &[Card::Mountain; 5])
            .battlefield(P1, &[Card::Ornithopter, Card::PhyrexianWalker])
            .hand(P0, &[Card::CleansingBeam])
            .actions(&[
                ME.casts(Card::CleansingBeam),
                ME.targets(Card::Ornithopter),
                Resolve,
                THEM.controls(Card::Ornithopter, 0),
                THEM.controls(Card::PhyrexianWalker, 1),
            ]),
    ];
}
