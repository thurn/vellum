// Generated from the card store by `just card header`: notes go below the end marker.
//! Savvy Hunter {1}{B}{G}
//! Creature — Human Warrior, 3/3
//!
//! Whenever this creature attacks or blocks, create a Food token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
//! Sacrifice two Foods: Draw a card.
// End of the generated card header.
// Phase draft b8c20170e749: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;
static PAIRED_EFFECT_0: Effect = create_tokens(you(), &FOOD, 1);

pub static CARD: CardDef = Printed::SavvyHunter
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Food),
            2,
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&FOOD]);
