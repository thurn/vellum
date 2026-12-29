// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalactite Dagger {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 colorless Shapeshifter creature token with changeling.
//! (It's every creature type.)
//! Equipped creature gets +1/+1 and is all creature types.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stalactite Dagger
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::StalactiteDagger
    .abilities(&[
        when_enters(&create_tokens(you(), &SHAPESHIFTER, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddEveryCreatureType,
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&SHAPESHIFTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
