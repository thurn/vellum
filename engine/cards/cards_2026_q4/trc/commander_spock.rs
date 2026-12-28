// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Spock {2}{G}{W}{U}
//! Legendary Creature — Vulcan Human Scientist, 3/5
//!
//! Strange new worlds — Whenever Commander Spock enters or attacks, reveal the top card of your
//! library. You may cast that card without paying its mana cost if that spell's mana value is equal
//! to or less than the number of differently named lands you control. If it's a land card, you may
//! put it onto the battlefield tapped. If that card is still on top of your library, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of differently named lands you control"
const LAND_NAMES: Amount =
    Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));
const TOP: Objects = top_of_library(&Players::You, 1);
/// The draw is for a card that was neither cast nor put onto the battlefield, so is still on top.
static REVEAL: Effect = sequence(&[
    reveal(TOP),
    Effect::MayCast {
        player: you(),
        card: TOP,
        terms: &CastTerms::FREE,
        free_below: Some(Amount::Plus(1, &LAND_NAMES)),
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    },
    if_then(
        Condition::Not(&Condition::Did),
        &sequence(&[
            if_then(
                Condition::Is(TOP, Filter::Types(Types::LAND)),
                &may(
                    you(),
                    &put_onto_battlefield(&PutOnto {
                        objects: TOP,
                        under: None,
                        tapped: true,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ),
            ),
            if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::CommanderSpock
    .abilities(&[
        when_enters(&REVEAL),
        whenever_attacks(&REVEAL).in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
