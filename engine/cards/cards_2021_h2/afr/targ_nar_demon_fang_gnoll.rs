// Generated from the card store by `just card header`: notes go below the end marker.
//! Targ Nar, Demon-Fang Gnoll {R}{G}
//! Legendary Creature — Gnoll, 2/2
//!
//! Pack tactics — Whenever Targ Nar attacks, if you attacked with creatures with total power 6 or
//! greater this combat, attacking creatures get +1/+0 until end of turn.
//! {2}{R}{G}: Double Targ Nar's power and toughness until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TargNarDemonFangGnoll
    .abilities(&[
        pack_tactics(&modify(
            permanents(Filter::All(&[creature(), Filter::Attacking])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}{R}{G}"))).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
