// Generated from the card store by `just card header`: notes go below the end marker.
//! Razia, Boros Archangel {4}{R}{R}{W}{W}
//! Legendary Creature — Angel, 6/3
//!
//! Flying, vigilance, haste
//! {T}: The next 3 damage that would be dealt to target creature you control this turn is dealt to
//! another target creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaziaBorosArchangel
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::creature().distinct(),
        ])
        .effect(&redirect_next_between_targets(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::RaziaBorosArchangel;
    const BEARS: &str = Card::GrizzlyBears;
    const WURM: &str = Card::CrawWurm;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        // The first Shock uses 2 of the 3, so 1 of the second is still dealt to the Wurm.
        Scenario::new("What is left of the 3 redirects part of later damage")
            .interaction(&[SHOCK])
            .battlefield(P0, &[THIS, BEARS])
            .battlefield(P1, &[WURM, Card::Mountain, Card::Mountain])
            .hand(P1, &[SHOCK, SHOCK])
            .actions(&[
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(BEARS),
                THEM.passes(),
                ME.activates(THIS, 0),
                ME.targets(BEARS),
                ME.targets(WURM),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets(BEARS),
                ME.controls(BEARS, 1),
            ]),
    ];
}
