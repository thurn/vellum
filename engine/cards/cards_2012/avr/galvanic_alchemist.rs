// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Alchemist {2}{U}
//! Creature — Human Wizard, 1/4
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, each of those creatures has "{2}{U}:
//! Untap this creature."
// End of the generated card header.
// Provisional (unread 67696c3d6a53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicAlchemist
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(this()))])
    .card();
