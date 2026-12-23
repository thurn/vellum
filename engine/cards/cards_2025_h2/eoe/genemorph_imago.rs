// Generated from the card store by `just card header`: notes go below the end marker.
//! Genemorph Imago {G}{U}
//! Creature — Insect Druid, 1/3
//!
//! Flying
//! Landfall — Whenever a land you control enters, target creature has base power and toughness 3/3
//! until end of turn. If you control six or more lands, that creature has base power and toughness
//! 6/6 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const SIX_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(6),
);

pub static CARD: CardDef = Printed::GenemorphImago
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .target(&TargetSpec::creature())
    .effect(&if_else(
        SIX_LANDS,
        &modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(6),
                &Amount::Fixed(6),
            )],
            Duration::EndOfTurn,
        ),
        &modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(3),
                &Amount::Fixed(3),
            )],
            Duration::EndOfTurn,
        ),
    ))
    .landfall()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
