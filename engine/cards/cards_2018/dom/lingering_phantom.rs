// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Phantom {5}{B}
//! Creature — Spirit, 5/4
//!
//! Whenever you cast a historic spell, you may pay {B}. If you do, return this card from your
//! graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 101f44ea9b4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LingeringPhantom
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
