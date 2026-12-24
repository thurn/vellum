// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonewood Invocation {3}{G}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Target creature gets +5/+5 and gains shroud until end of turn. (It can't be the target of spells
//! or abilities.)
// End of the generated card header.
// Provisional (unread cb3977d0627b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonewoodInvocation
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(5, 5),
                    Modification::AddKeywords(Keywords::SHROUD),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
