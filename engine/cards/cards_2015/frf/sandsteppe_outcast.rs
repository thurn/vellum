// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandsteppe Outcast {2}{W}
//! Creature — Human Warrior, 2/1
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread 3552bdf6eceb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sandsteppe Outcast
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SandsteppeOutcast
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(&create_tokens(you(), &SPIRIT, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&SPIRIT]);
