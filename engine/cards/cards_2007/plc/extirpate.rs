// Generated from the card store by `just card header`: notes go below the end marker.
//! Extirpate {B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Choose target card in a graveyard other than a basic land card. Search its owner's graveyard,
//! hand, and library for all cards with the same name as that card and exile them. Then that player
//! shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_CARD: Objects = target();

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));

pub static CARD: CardDef = Printed::Extirpate
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::graveyard_card(NOT_BASIC_LAND))
            .effect(&search_zones(
                you(),
                &Players::OwnerOf(THAT_CARD),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&THAT_CARD),
                Found::ExileAll,
            )),
    ])
    .card();
