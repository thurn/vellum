// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Ugly-Looking Goblin {5}{B}
//! Creature — Goblin Soldier, 4/4
//!
//! Each creature you control with a +1/+1 counter on it has menace. (It can't be blocked except by
//! two or more creatures.)
//!
//! Clap! Snap! {1}{B}
//! Sorcery — Adventure
//!
//! Amass Goblins 2. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread b61158916090, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GreatUglyLookingGoblin,
    PrintedShape::GreatUglyLookingGoblin,
    &[
        Printed::GreatUglyLookingGoblin.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        })]),
        Printed::ClapSnap.abilities(&[Ability::spell().effect(&amass(crate::tokens::GOBLINS, 2))]),
    ],
)
.creating(&[&crate::tokens::GOBLIN_ARMY]);
