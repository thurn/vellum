// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosnakht, Heir of Rohgahh {R}
//! Legendary Creature — Kobold Warrior, 0/1
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! Heroic — Whenever you cast a spell that targets Rosnakht, create a 0/1 red Kobold creature token
//! named Kobolds of Kher Keep.
// End of the generated card header.
// Provisional (unread 3d83ff9d1f62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rosnakht, Heir of Rohgahh
static KOBOLDS_OF_KHER_KEEP: CardDef = Token::KoboldsOfKherKeep.card();

pub static CARD: CardDef = Printed::RosnakhtHeirOfRohgahh
    .abilities(&[
        Ability::battle_cry(),
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&create_tokens(you(), &KOBOLDS_OF_KHER_KEEP, 1)),
    ])
    .card()
    .creating(&[&KOBOLDS_OF_KHER_KEEP]);
