// Generated from the card store by `just card header`: notes go below the end marker.
//! Fendeep Summoner {4}{B}
//! Creature — Treefolk Shaman, 3/5
//!
//! {T}: Up to two target Swamps each become 3/5 Treefolk Warrior creatures in addition to their
//! other types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FendeepSummoner
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Swamp),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Treefolk),
                Modification::AddSubtype(Subtype::Warrior),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
