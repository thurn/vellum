// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Sanctions {3}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! When this creature enters, you may exile target nonland permanent an opponent controls until
//! this creature leaves the battlefield.
//! Embalm {5}{W} ({5}{W}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Angel with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread f4d85ee18386, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfSanctions
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&may(you(), &exile_until_this_leaves(target()))),
        Ability::embalm(mana("{5}{W}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
