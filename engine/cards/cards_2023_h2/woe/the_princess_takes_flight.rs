// Generated from the card store by `just card header`: notes go below the end marker.
//! The Princess Takes Flight {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile up to one target creature.
//! II — Target creature you control gets +2/+2 and gains flying until end of turn.
//! III — Return the exiled card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThePrincessTakesFlight
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&exile_linked(target())),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
        Ability::chapter(3).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .card();
