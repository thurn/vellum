// Generated from the card store by `just card header`: notes go below the end marker.
//! Befriending the Moths {3}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Target creature you control gets +1/+1 and gains flying until end of turn.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Imperial Moth
//! Enchantment Creature — Insect, 2/4
//!
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BefriendingTheMoths,
    PrintedShape::BefriendingTheMoths,
    &[
        Printed::BefriendingTheMoths.abilities(&[
            Ability::chapters::<1, 2>()
                .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::ImperialMoth.keywords(Keywords::FLYING),
    ],
);
