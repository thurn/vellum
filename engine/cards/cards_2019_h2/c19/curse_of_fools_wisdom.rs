// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Fool's Wisdom {4}{B}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player draws a card, they lose 2 life and you gain 2 life.
//! Madness {3}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfFoolsWisdom
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::draws(Players::Enchanted)).effect(&sequence(&[
            lose_life(that_player(), 2),
            gain_life(you(), 2),
        ])),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{B}"))])
    .card();
