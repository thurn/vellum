// Generated from the card store by `just card header`: notes go below the end marker.
//! Induce Despair {2}{B}
//! Instant
//!
//! As an additional cost to cast this spell, reveal a creature card from your hand.
//! Target creature gets -X/-X until end of turn, where X is the revealed card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_IN_HAND: Objects = Objects::All {
    zone: Zone::Hand,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};
const REVEALED_VALUE: Amount = Amount::ManaValue(Objects::Paid(CostAction::Choose));
pub static CARD: CardDef = Printed::InduceDespair
    .additional_cost(&[CostPart::choose(&CREATURE_IN_HAND)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &REVEALED_VALUE,
                &REVEALED_VALUE,
                PtSigns::Minus,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
