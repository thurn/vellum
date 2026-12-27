// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Matriarch {2}{U}{U}
//! Creature — Merfolk, 2/3
//!
//! {T}: Gain control of target creature for as long as that creature is enchanted.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterMatriarch
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileAffectedMatches(&Filter::Enchanted { ours: false }),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MATRIARCH: &str = Card::RootwaterMatriarch;
    const STRENGTH: &str = Card::HolyStrength;
    const DISENCHANT: &str = Card::Disenchant;

    pub const SCENARIOS: &[Scenario] = &[
        // Untapping ends nothing, and the last Aura leaving does.
        Scenario::new("Rootwater Matriarch keeps a creature until its Aura is gone")
            .interaction(&[STRENGTH, DISENCHANT])
            .battlefield(P0, &[MATRIARCH, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[STRENGTH, DISENCHANT])
            .actions(&[
                ME.casts(STRENGTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(MATRIARCH, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(MATRIARCH, 0),
                ME.controls(Prop::Vanilla, 1),
                ME.casts(DISENCHANT),
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // A ruling: "Can target an unenchanted creature but has no effect on that creature."
        Scenario::new("Rootwater Matriarch does nothing to a creature with no Aura")
            .interaction(&[STRENGTH])
            .battlefield(P0, &[MATRIARCH, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[STRENGTH])
            .actions(&[
                ME.activates(MATRIARCH, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.casts(STRENGTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
