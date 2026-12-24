// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Challenger {R}{W}
//! Creature — Human Soldier, 2/3
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! {2}{R}{W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4856693b65a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosChallenger
    .abilities(&[
        Ability::mentor(),
        Ability::activated(Cost::mana(mana("{2}{R}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
