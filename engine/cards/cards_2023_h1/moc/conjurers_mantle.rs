// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjurer's Mantle {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance.
//! Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a
//! card that shares a creature type with that creature from among them and put it into your hand.
//! Put the rest on the bottom of your library in a random order.
//! Equip {1}
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConjurersMantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &dig(
                you(),
                6,
                Taken::Choose(&may_reveal_into_hand(Filter::SharesCreatureTypeWithObjects(
                    &Objects::AttachedTo,
                ))),
                LibraryOrder::Random,
            ),
        ),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
