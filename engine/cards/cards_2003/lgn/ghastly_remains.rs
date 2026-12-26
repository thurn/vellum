// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Remains {B}{B}{B}
//! Creature — Zombie, 0/0
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in
//! your hand.)
//! At the beginning of your upkeep, if this card is in your graveyard, you may pay {B}{B}{B}. If
//! you do, return it to your hand.
// End of the generated card header.
// Provisional (unread a4d57fd64b29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyRemains
    .abilities(&[
        Ability::amplify(1),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{B}{B}{B}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
