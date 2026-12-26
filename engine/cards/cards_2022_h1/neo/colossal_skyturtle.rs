// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Skyturtle {4}{G}{G}{U}
//! Enchantment Creature — Turtle, 6/5
//!
//! Flying, ward {2}
//! Channel — {2}{G}, Discard this card: Return target card from your graveyard to your hand.
//! Channel — {1}{U}, Discard this card: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalSkyturtle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::channel(mana("{2}{G}"))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target())),
        Ability::channel(mana("{1}{U}"))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
