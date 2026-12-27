// Generated from the card store by `just card header`: notes go below the end marker.
//! Retribution of the Ancients {B}
//! Enchantment
//!
//! {B}, Remove X +1/+1 counters from among creatures you control: Target creature gets -X/-X until
//! end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetributionOfTheAncients
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::remove_counters_among_x(
            CounterKind::PlusOne,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();
