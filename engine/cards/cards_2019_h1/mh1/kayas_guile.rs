// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya's Guile {1}{W}{B}
//! Instant
//!
//! Choose two —
//! • Each opponent sacrifices a creature of their choice.
//! • Exile all opponents' graveyards.
//! • Create a 1/1 white and black Spirit creature token with flying.
//! • You gain 4 life.
//! Entwine {3} (Choose all if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kaya's Guile
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KayasGuile
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &sacrifice_chosen(each_opponent(), Filter::Types(Types::CREATURE), 1),
                &[],
            ),
            Mode::new(
                &exile(cards_in(Zone::Graveyard, &each_opponent(), Filter::Any)),
                &[],
            ),
            Mode::new(&create_tokens(you(), &SPIRIT, 1), &[]),
            Mode::new(&gain_life(you(), 4), &[]),
        ],
    ))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{3}"),
        parts: &[],
    }])
    .card()
    .creating(&[&SPIRIT]);
