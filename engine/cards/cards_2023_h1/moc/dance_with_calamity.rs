// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance with Calamity {7}{R}
//! Sorcery
//!
//! Shuffle your library. As many times as you choose, you may exile the top card of your library.
//! If the total mana value of the cards exiled this way is 13 or less, you may cast any number of
//! spells from among those cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_TOP: Effect = exile(top_of_library(&Players::You, 1));

pub static CARD: CardDef = Printed::DanceWithCalamity
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle(you()),
        may(you(), &may_repeat(you(), &EXILE_TOP)),
        if_then(
            Condition::Compare(
                Amount::ManaValue(Objects::ExiledThisWay),
                Comparison::AtMost,
                Amount::Fixed(13),
            ),
            &Effect::MayCast {
                player: you(),
                card: Objects::ExiledThisWay,
                terms: &CastTerms::FREE,
                free_below: None,
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: true,
                instead: None,
            },
        ),
    ]))])
    .card();
