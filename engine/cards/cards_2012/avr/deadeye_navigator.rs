// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Navigator {4}{U}{U}
//! Creature — Spirit, 5/5
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Deadeye Navigator is paired with another creature, each of those creatures has
//! "{1}{U}: Exile this creature, then return it to the battlefield under your control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeNavigator
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&sequence(&[
            exile(this()),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
    ])
    .card();
