// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Gravship {2}{B}
//! Artifact — Spacecraft, 3/2
//!
//! When this Spacecraft enters, mill three cards, then return a creature or Spacecraft card from
//! your graveyard to your hand.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying, lifelink
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static RAISE: Effect = sequence(&[
    mill(you(), 3),
    choose_cards_among(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Spacecraft)]),
        ),
        1,
    ),
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::FellGravship
    .abilities(&[
        when_enters(&RAISE),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
        ])),
    ])
    .card();
