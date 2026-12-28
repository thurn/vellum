// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuriken {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}, Unattach Shuriken: Shuriken deals 2 damage to target creature. That
//! creature's controller gains control of Shuriken unless it was unattached from a Ninja."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shuriken
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::unattach_granter(),
    ]))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        damage_from(
            granter(),
            &Recipients::Permanents(target()),
            Amount::Fixed(2),
        ),
        if_then(
            Condition::Not(&Condition::UnattachedFrom(&Filter::Subtype(Subtype::Ninja))),
            &modify(
                granter(),
                &[Modification::ControlBy(&Players::ControllerOf(target()))],
                Duration::Indefinite,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHURIKEN: &str = Card::Shuriken;
    const NINJA: &str = Card::NinjaOfTheDeepHours;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the damaged creature's controller gains control of Shuriken")
            .battlefield(P0, &[SHURIKEN, Prop::Vanilla, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(SHURIKEN, 1),
                ME.activates_granted(Prop::Vanilla, 0),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.controls(SHURIKEN, 1),
                ME.controls(SHURIKEN, 0),
            ]),
        Scenario::new("a Ninja that throws Shuriken keeps it")
            .interaction(&[NINJA])
            .battlefield(P0, &[SHURIKEN, NINJA, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(SHURIKEN, 1),
                ME.activates_granted(NINJA, 0),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.controls(SHURIKEN, 1),
            ]),
    ];
}
