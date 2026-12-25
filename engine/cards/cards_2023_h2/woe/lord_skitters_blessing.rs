// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Skitter's Blessing {1}{B}
//! Enchantment
//!
//! When this enchantment enters, create a Wicked Role token attached to target creature you
//! control. (Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent
//! loses 1 life.)
//! At the beginning of your draw step, if you control an enchanted creature, you lose 1 life and
//! you draw an additional card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::LordSkittersBlessing
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&create_role(&WICKED_ROLE, target()))),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Enchanted { ours: false },
                Filter::Whose(&Players::You),
            ]))))
            .effect(&sequence(&[lose_life(you(), 1), draw(you(), 1)])),
    ])
    .card()
    .creating(&[&WICKED_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
