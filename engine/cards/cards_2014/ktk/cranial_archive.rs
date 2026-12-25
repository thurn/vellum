// Generated from the card store by `just card header`: notes go below the end marker.
//! Cranial Archive {2}
//! Artifact
//!
//! {2}, Exile this artifact: Target player shuffles their graveyard into their library. Draw a
//! card.
// End of the generated card header.
// Provisional (unread 837b656a7a4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CranialArchive
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::This(CostAction::Exile)]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                shuffle_into(target_player(), graveyard_of(&target_player())),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
