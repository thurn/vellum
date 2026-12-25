// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Axe {G}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has "Whenever this creature attacks, it gains your choice of
//! trample or deathtouch until end of turn."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d16c4d8f05d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .grants(&[whenever_attacks(&modify_by_choice(
        this(),
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
