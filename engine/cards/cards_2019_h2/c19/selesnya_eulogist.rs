// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Eulogist {2}{G}
//! Creature — Centaur Druid, 3/3
//!
//! {2}{G}: Exile target creature card from a graveyard, then populate. (Create a token that's a
//! copy of a creature token you control.)
// End of the generated card header.
// Provisional (unread 4678b8f82c9c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaEulogist
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[exile(target()), populate()]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
