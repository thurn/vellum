// Generated from the card store by `just card header`: notes go below the end marker.
//! Shocker, Unshakable {4}{R}{R}
//! Legendary Creature — Human Rogue Villain, 5/5
//!
//! During your turn, Shocker has first strike.
//! Vibro-Shock Gauntlets — When Shocker enters, he deals 2 damage to target creature and 2 damage
//! to that creature's controller.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShockerUnshakable
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(you())),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        when_enters(&Effect::DealDamage {
            to: Recipients::Both(its_controller(), target()),
            amount: Amount::Fixed(2),
        })
        .target(&TargetSpec::creature()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Vibro-Shock Gauntlets")])
    .card();
