// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Polymorph {5}{U}
//! Sorcery
//!
//! Exile all creatures you control, then reveal cards from the top of your library until you reveal
//! that many creature cards. Put all creature cards revealed this way onto the battlefield, then
//! shuffle the rest of the revealed cards into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutTo, Revealed};

pub static CARD: CardDef = Printed::MassPolymorph
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(creature_you_control())),
        Effect::RevealUntilCounted {
            player: you(),
            filter: creature(),
            count: Amount::ThatMany,
            then: &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
