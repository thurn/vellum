// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of the Amesha {2}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! {W}{U}{B}{R}{G}: Until end of turn, this creature becomes an Angel, gets +3/+3, and gains flying
//! and lifelink.
// End of the generated card header.
// Phase draft 169f8b29d524: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfTheAmesha
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Angel),
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
