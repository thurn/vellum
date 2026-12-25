// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclopean Giant {2}{B}{B}
//! Creature — Zombie Giant, 4/2
//!
//! When this creature dies, target land becomes a Swamp. Exile this card.
// End of the generated card header.
// Provisional (unread 0694b82bef99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopeanGiant
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
                Duration::Indefinite,
            ),
            exile(that_card_from_your_graveyard()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
