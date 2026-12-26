// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritmonger {3}{B}{G}
//! Creature — Beast, 6/6
//!
//! Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature.
//! {B}: Regenerate this creature.
//! {G}: This creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 22cb4cd61c45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Spiritmonger
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
