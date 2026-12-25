// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Ghost {1}{W}
//! Creature — Spirit, 1/1
//!
//! {W}, {T}: Exile target land you control, then return it to the battlefield under your control.
// End of the generated card header.
// Provisional (unread e222de95b9c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinGhost
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
