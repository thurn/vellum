// Generated from the card store by `just card header`: notes go below the end marker.
//! Synod Artificer {2}{U}
//! Creature — Vedalken Artificer, 1/2
//!
//! {X}, {T}: Tap X target noncreature artifacts.
//! {X}, {T}: Untap X target noncreature artifacts.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynodArtificer
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARTIFICER: &str = Card::SynodArtificer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("activates with X = 0 when there are no noncreature artifacts")
                .battlefield(P0, &[ARTIFICER])
                .actions(&[ME.activates(ARTIFICER, 1), Resolve, ME.tapped(ARTIFICER, 1)]),
        ];
}
