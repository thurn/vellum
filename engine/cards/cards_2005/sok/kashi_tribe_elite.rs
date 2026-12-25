// Generated from the card store by `just card header`: notes go below the end marker.
//! Kashi-Tribe Elite {1}{G}{G}
//! Creature — Snake Warrior, 2/3
//!
//! Legendary Snakes you control have shroud. (They can't be the targets of spells or abilities.)
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 988d89a95097, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KashiTribeElite
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Subtype(Subtype::Snake),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
    ])
    .card();
