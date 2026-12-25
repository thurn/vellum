// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Crop-Mate {2}{W}
//! Creature — Human Warrior, 3/2
//!
//! You may exert this creature as it attacks. When you do, return target creature card with mana
//! value 2 or less from your graveyard to the battlefield. (An exerted creature won't untap during
//! your next untap step.)
// End of the generated card header.
// Provisional (unread 3313949c4269, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevotedCropMate
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
