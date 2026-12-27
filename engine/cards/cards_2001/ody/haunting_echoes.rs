// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Echoes {3}{B}{B}
//! Sorcery
//!
//! Exile all cards from target player's graveyard other than basic land cards. For each card exiled
//! this way, search that player's library for all cards with the same name as that card and exile
//! them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));

pub static CARD: CardDef = Printed::HauntingEchoes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(cards_in(Zone::Graveyard, &target_player(), NOT_BASIC_LAND)),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Library],
                Filter::SameNameAs(&Objects::ExiledThisWay),
                Found::Exile,
            ),
        ]))])
    .card();
