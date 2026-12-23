// Generated from the card store by `just card header`: notes go below the end marker.
//! Larval Scoutlander {2}{G}
//! Artifact — Spacecraft, 3/3
//!
//! When this Spacecraft enters, you may sacrifice a land or Lander. If you do, search your library
//! for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_TO_SEARCH: Effect = sequence(&[
    may(
        you(),
        &sacrifice_chosen(
            you(),
            Filter::AnyOf(&[land(), Filter::Subtype(Subtype::Lander)]),
            1,
        ),
    ),
    if_then(
        if_you_do(),
        &Effect::Search {
            player: you(),
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
    ),
]);

pub static CARD: CardDef = Printed::LarvalScoutlander
    .abilities(&[
        when_enters(&SACRIFICE_TO_SEARCH),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
