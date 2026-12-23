// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Cie'th {2}{B}
//! Creature — Mutant Horror, 3/3
//!
//! This creature enters tapped.
//! Whenever you cast a noncreature spell, you may pay {B}. If you do, return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingCieth
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
