// Generated from the card store by `just card header`: notes go below the end marker.
//! Sowing Salt {2}{R}{R}
//! Sorcery
//!
//! Exile target nonbasic land. Search its controller's graveyard, hand, and library for all cards
//! with the same name as that land and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SowingSalt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonbasic_land()))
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
