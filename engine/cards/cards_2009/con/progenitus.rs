// Generated from the card store by `just card header`: notes go below the end marker.
//! Progenitus {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}
//! Legendary Creature — Hydra Avatar, 10/10
//!
//! Protection from everything
//! If Progenitus would be put into a graveyard from anywhere, reveal Progenitus and shuffle it into
//! its owner's library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Progenitus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                SourceClass::Everything,
            ))],
        }),
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();
