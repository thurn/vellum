// Generated from the card store by `just card header`: notes go below the end marker.
//! Legacy Weapon {7}
//! Legendary Artifact
//!
//! {W}{U}{B}{R}{G}: Exile target permanent.
//! If Legacy Weapon would be put into a graveyard from anywhere, reveal Legacy Weapon and shuffle
//! it into its owner's library instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegacyWeapon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&exile(target())),
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();
