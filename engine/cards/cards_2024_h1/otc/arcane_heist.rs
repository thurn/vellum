// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Heist {2}{U}{U}
//! Sorcery
//!
//! You may cast target instant or sorcery card from an opponent's graveyard without paying its mana
//! cost. If that spell would be put into their graveyard, exile it instead.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms = CastTerms::FREE.exiled_instead();

pub static CARD: CardDef = Printed::ArcaneHeist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[instant_or_sorcery(), Filter::Owned(&Players::EachOpponent)]),
        ))
        .effect(&sequence(&[may_cast_on(you(), target(), &TERMS), cipher()]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
