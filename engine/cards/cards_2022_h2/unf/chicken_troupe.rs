// Generated from the card store by `just card header`: notes go below the end marker.
//! Chicken Troupe {1}{G}
//! Creature — Bird Performer, 2/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When Chicken Troupe enters, you get {TK}, then you may put a sticker on a nonland permanent you
//! own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChickenTroupe
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 1),
            may_put_sticker(nonland_permanent_you_own()),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
