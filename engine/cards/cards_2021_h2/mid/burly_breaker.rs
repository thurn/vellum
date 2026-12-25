// Generated from the card store by `just card header`: notes go below the end marker.
//! Burly Breaker {3}{G}{G}
//! Creature — Human Werewolf, 6/5
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Dire-Strain Demolisher
//! Creature — Werewolf, 8/7
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread 0b1ae444aa6e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BurlyBreaker,
    PrintedShape::BurlyBreaker,
    &[
        Printed::BurlyBreaker
            .abilities(&[Ability::daybound(), Ability::ward(Cost::mana(mana("{1}")))]),
        Printed::DireStrainDemolisher.abilities(&[
            Ability::nightbound(),
            Ability::ward(Cost::mana(mana("{3}"))),
        ]),
    ],
);
