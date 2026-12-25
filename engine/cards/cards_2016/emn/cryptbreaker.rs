// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptbreaker {B}
//! Creature — Zombie, 1/1
//!
//! {1}{B}, {T}, Discard a card: Create a 2/2 black Zombie creature token.
//! Tap three untapped Zombies you control: You draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread 853f1c67d097, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cryptbreaker
use vellum_card::cost::{Chosen, Measure};
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::Cryptbreaker
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&ZOMBIE]);
