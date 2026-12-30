// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sound of Drums {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is goaded.
//! If enchanted creature would deal combat damage to a permanent or player, it deals double that
//! damage instead.
//! {2}{R}: Return this card from your graveyard to your hand.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TheSoundOfDrums
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::Multiply(2),
        }),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
