// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Vampire Lord {4}{B}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! +1: Up to one target creature gets +2/+0 until end of turn.
//! −2: Sorin deals 4 damage to any target. You gain 4 life.
//! −8: Until end of turn, each Vampire you control gains "{T}: Gain control of target creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorinVampireLord
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(4),
                gain_life(you(), 4),
            ])),
        Ability::activated(Cost::loyalty(-8)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vampire),
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
