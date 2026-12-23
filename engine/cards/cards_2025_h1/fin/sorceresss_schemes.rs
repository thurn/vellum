// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorceress's Schemes {3}{R}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard or exiled card with flashback you own
//! to your hand. Add {R}.
//! Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target instant or sorcery card from your graveyard or exiled card with flashback you own".
const CARD_TO_RETURN: Filter = Filter::All(&[
    Filter::Owned(&Players::You),
    Filter::AnyOf(&[
        Filter::All(&[
            Filter::InZone(Zone::Graveyard),
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ]),
        Filter::All(&[Filter::InZone(Zone::Exile), Filter::HasFlashback]),
    ]),
]);

pub static CARD: CardDef = Printed::SorceresssSchemes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardOrExiledCard,
            CARD_TO_RETURN,
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
