// Generated from the card store by `just card header`: notes go below the end marker.
//! Homing Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Each Sliver card in each player's hand has slivercycling {3}.
//! Slivercycling {3} ({3}, Discard this card: Search your library for a Sliver card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SLIVER: TypecyclingSearch = typecycling_search(Filter::Subtype(Subtype::Sliver));

/// "Each Sliver card in each player's hand".
const SLIVER_CARDS: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Sliver), Filter::InZone(Zone::Hand)]);

pub static CARD: CardDef = Printed::HomingSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(SLIVER_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::typecycling(mana("{3}"), &SLIVER),
    ])
    .grants(&[Ability::typecycling(mana("{3}"), &SLIVER)])
    .card();
