// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Commander {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {1}{W}{W}: Target Knight creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4dcdb47e307b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhalfirinCommander
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Knight),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::flanking(),
    ])
    .card();
