// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Death {1}{U}{B}
//! Creature — Zombie Wizard, 3/1
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! At the beginning of your upkeep, if this card is in your graveyard, you may pay 1 life. If you
//! do, return it to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfDeath
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
