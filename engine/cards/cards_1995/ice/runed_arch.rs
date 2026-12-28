// Generated from the card store by `just card header`: notes go below the end marker.
//! Runed Arch {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {X}, {T}, Sacrifice this artifact: X target creatures with power 2 or less can't be blocked this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunedArch
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCH: &str = Card::RunedArch;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("X is 0 with no creature to target")
        .battlefield(P0, &[ARCH])
        .actions(&[
            ME.activates(ARCH, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, ARCH, 1),
        ])];
}
