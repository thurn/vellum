// Generated from the card store by `just card header`: notes go below the end marker.
//! The Witch's Vanity {1}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target creature an opponent controls with mana value 2 or less.
//! II — Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
//! III — Create a Wicked Role token attached to target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::TheWitchsVanity
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
                mana_value_at_most(2),
            ])))
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&Effect::Keyword(&create_role(&WICKED_ROLE, target()))),
    ])
    .card()
    .creating(&[&FOOD, &WICKED_ROLE]);
