// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasinger {1}{U}{U}
//! Creature — Merfolk, 0/1
//!
//! When you control no Islands, sacrifice this creature.
//! You may choose not to untap this creature during your untap step.
//! {T}: Gain control of target creature whose controller controls an Island for as long as you
//! control this creature and this creature remains tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seasinger
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::ControllerControls(&Filter::Subtype(Subtype::Island)),
            ])))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED),
            )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEASINGER: &str = Card::Seasinger;
    const ISLAND: &str = Card::Island;
    const DUAL: &str = Card::VolcanicIsland;
    const BOOMERANG: &str = Card::Boomerang;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only a creature whose controller controls an Island can be taken")
            .seats(3)
            .battlefield(P0, &[SEASINGER, ISLAND])
            .battlefield(P1, &[Prop::Vanilla, Card::Forest])
            .battlefield(P2, &[Prop::GreenCreature, ISLAND])
            .actions(&[
                ME.activates(SEASINGER, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Losing the only Island before the ability resolves saves the creature")
            .interaction(&[BOOMERANG, DUAL])
            .battlefield(P0, &[SEASINGER, ISLAND, ISLAND])
            .battlefield(P1, &[Prop::Vanilla, DUAL])
            .hand(P0, &[BOOMERANG])
            .actions(&[
                ME.activates(SEASINGER, 2),
                ME.targets(Prop::Vanilla),
                ME.casts(BOOMERANG),
                ME.targets(DUAL),
                Resolve,
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
