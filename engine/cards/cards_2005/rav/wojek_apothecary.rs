// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Apothecary {2}{W}{W}
//! Creature — Human Cleric, 1/1
//!
//! Radiance — {T}: Prevent the next 1 damage that would be dealt to target creature and each other
//! creature that shares a color with it this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::WojekApothecary
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(RADIANCE), 1))])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature gets its own shield of 1: using one leaves the others.
        Scenario::new("Wojek Apothecary shields each creature of the group by 1")
            .interaction(&[Card::Shock])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::WojekApothecary,
                    Card::Watchwolf,
                    Card::GrizzlyBears,
                    Card::RuneclawBear,
                ],
            )
            .hand(P0, &[Card::Shock, Card::Shock])
            .actions(&[
                ME.activates(Card::WojekApothecary, 0),
                ME.targets(Card::Watchwolf),
                Resolve,
                ME.casts(Card::Shock),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.casts(Card::Shock),
                ME.targets(Card::RuneclawBear),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.controls(Card::RuneclawBear, 1),
            ]),
    ];
}
