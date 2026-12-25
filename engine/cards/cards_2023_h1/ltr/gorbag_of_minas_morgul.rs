// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorbag of Minas Morgul {1}{B}
//! Legendary Creature — Orc Soldier, 2/2
//!
//! Whenever a Goblin or Orc you control deals combat damage to a player, you may sacrifice it. When
//! you do, choose one —
//! • Draw a card.
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

static GOBLIN_OR_ORC: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Subtype(Subtype::Orc),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::GorbagOfMinasMorgul
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(GOBLIN_OR_ORC),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            may(you(), &sacrifice(Objects::TriggeredOn)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&Modal::choose_one(&[
            Mode::new(&draw(you(), 1), &[]),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
