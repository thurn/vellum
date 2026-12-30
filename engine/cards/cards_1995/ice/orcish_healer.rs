// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Healer {R}{R}
//! Creature — Orc Cleric, 1/1
//!
//! {R}{R}, {T}: Target creature can't be regenerated this turn.
//! {B}{B}{R}, {T}: Regenerate target black or green creature.
//! {R}{G}{G}, {T}: Regenerate target black or green creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK_OR_GREEN: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::OrcishHealer
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{B}{B}{R}"), &[CostPart::TAP]))
            .target(&BLACK_OR_GREEN)
            .effect(&regenerate(target())),
        Ability::activated(Cost::of(mana("{R}{G}{G}"), &[CostPart::TAP]))
            .target(&BLACK_OR_GREEN)
            .effect(&regenerate(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
