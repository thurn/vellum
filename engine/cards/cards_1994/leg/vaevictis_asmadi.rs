// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaevictis Asmadi {2}{B}{B}{R}{R}{G}{G}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying
//! At the beginning of your upkeep, sacrifice Vaevictis Asmadi unless you pay {B}{R}{G}.
//! {B}: Vaevictis Asmadi gets +1/+0 until end of turn.
//! {R}: Vaevictis Asmadi gets +1/+0 until end of turn.
//! {G}: Vaevictis Asmadi gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 38e291e082f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::VaevictisAsmadi
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}{R}{G}"))),
            Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
            Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
            Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        ])
        .card();
