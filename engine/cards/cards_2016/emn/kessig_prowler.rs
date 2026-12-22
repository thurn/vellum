// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Prowler {G}
//! Creature — Werewolf Horror, 2/1
//!
//! {4}{G}: Transform this creature.
//!
//! Sinuous Predator
//! Creature — Eldrazi Werewolf, 4/4
//!
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Phase draft bf0345d93902: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KessigProwler,
    PrintedShape::KessigProwler,
    &[
        Printed::KessigProwler.abilities(&[
            Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&transform(this()))
        ]),
        Printed::SinuousPredator.abilities(&[Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::AtMost(1),
        ))]),
    ],
);
