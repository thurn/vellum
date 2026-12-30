// Generated from the card store by `just card header`: notes go below the end marker.
//! Mtenda Lion {G}
//! Creature — Cat, 2/1
//!
//! Whenever this creature attacks, defending player may pay {U}. If that player does, prevent all
//! combat damage that would be dealt by this creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MtendaLion
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay_cost(defending_player(), Cost::mana(mana("{U}"))),
        if_then(
            Condition::Did,
            &prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ),
        ),
    ]))])
    .card();
