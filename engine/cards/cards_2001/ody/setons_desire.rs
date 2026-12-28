// Generated from the card store by `just card header`: notes go below the end marker.
//! Seton's Desire {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! Threshold — As long as there are seven or more cards in your graveyard, all creatures able to
//! block enchanted creature do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::SetonsDesire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&THRESHOLD),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
