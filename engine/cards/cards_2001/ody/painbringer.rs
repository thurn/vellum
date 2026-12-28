// Generated from the card store by `just card header`: notes go below the end marker.
//! Painbringer {2}{B}{B}
//! Creature — Human Minion, 1/1
//!
//! {T}, Exile any number of cards from your graveyard: Target creature gets -X/-X until end of
//! turn, where X is the number of cards exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Painbringer
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile_x_from_graveyard(Filter::Any),
    ]))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();
