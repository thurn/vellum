// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Druid {2}{G}
//! Creature — Elf Druid, 1/2
//!
//! {G}, {T}: Target land becomes a 2/2 green creature that's still a land. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Provisional (unread 9201ea82a180, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionDruid
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::SetColors(Colors::GREEN),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::Indefinite,
            ))],
    )
    .card();
