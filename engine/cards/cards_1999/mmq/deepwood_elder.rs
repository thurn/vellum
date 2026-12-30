// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Elder {G}{G}
//! Creature — Dryad Spellshaper, 2/2
//!
//! {X}{G}{G}, {T}, Discard a card: X target lands become Forests until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodElder
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{G}{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::exactly_x(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&modify(
        target(),
        &[Modification::SetLandTypes(BasicLandTypes::FOREST)],
        Duration::EndOfTurn,
    ))])
    .card();
