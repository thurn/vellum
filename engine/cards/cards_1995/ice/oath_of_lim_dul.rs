// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Lim-Dûl {3}{B}
//! Enchantment
//!
//! Whenever you lose life, for each 1 life you lost, sacrifice a permanent other than this
//! enchantment unless you discard a card. (Damage dealt to you causes you to lose life.)
//! {B}{B}: Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfLimDul
    .abilities(&[
        Ability::triggered(&const { Trigger::loses_life(Players::You) }).effect(&Effect::Repeat {
            player: you(),
            body: &unless(
                &Effect::SacrificeChosen {
                    player: you(),
                    filter: Filter::Not(&Filter::OneOf(&Objects::This)),
                    count: Amount::Fixed(1),
                    distinct_types: Types::NONE,
                    other: false,
                },
                you(),
                Cost::of_parts(&[CostPart::discard(Filter::Any)]),
            ),
            stop: Stop::Times(&Amount::Carried),
        }),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&draw(you(), 1)),
    ])
    .card();
