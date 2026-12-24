// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Satchel {2}
//! Artifact
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, put a book counter on this
//! artifact.
//! {T}, Remove a book counter from this artifact: Add {C}.
//! {3}, {T}, Remove three book counters from this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 033f95b0d370, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellSatchel
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .effect(&add_counters(this(), CounterKind::Book, 1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Book)]),
            ManaSet::one(ManaColor::Colorless),
        ),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Book, 3)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
