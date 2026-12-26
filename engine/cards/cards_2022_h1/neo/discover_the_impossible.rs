// Generated from the card store by `just card header`: notes go below the end marker.
//! Discover the Impossible {2}{U}
//! Instant
//!
//! Look at the top five cards of your library. Exile one of them face down and put the rest on the
//! bottom of your library in a random order. You may cast the exiled card without paying its mana
//! cost if it's an instant spell with mana value 2 or less. If you don't, put that card into your
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHEAP_INSTANT: CastTerms = CastTerms::FREE.spells(&Filter::Types(Types::INSTANT));

pub static CARD: CardDef = Printed::DiscoverTheImpossible
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_face_down(you(), &Players::You, 5, 1),
        Effect::MayCast {
            player: you(),
            card: those(),
            terms: &CHEAP_INSTANT,
            // Mana value 2 or less.
            free_below: Some(Amount::Fixed(3)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
        if_then(
            Condition::Not(&Condition::Did),
            &return_to_hand(Objects::ExiledWithThis),
        ),
    ]))])
    .card();
