// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter {2}{G}{G}
//! Sorcery
//!
//! Exile target artifact. Search its controller's graveyard, hand, and library for all cards with
//! the same name as that artifact and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Splinter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
        .effect(&sequence(&[
            exile(target()),
            search_zones(
                you(),
                &Players::ControllerOf(target()),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&target()),
                Found::ExileAll,
            ),
        ]))])
    .card();
