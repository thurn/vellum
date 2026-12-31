// Generated from the card store by `just card header`: notes go below the end marker.
//! Parapet {1}{W}
//! Enchantment
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! Creatures you control get +0/+1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Parapet
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
