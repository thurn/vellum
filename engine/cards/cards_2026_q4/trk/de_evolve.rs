// Generated from the card store by `just card header`: notes go below the end marker.
//! De-evolve {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -4/-0, can't block, and is a Salamander. (It loses all other creature
//! types.)
//! Threshold — At the beginning of each upkeep, if there are seven or more cards in your graveyard,
//! exile enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeEvolve
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-4, 0),
                Modification::SetSubtype(Subtype::Salamander),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&exile(Objects::AttachedTo)),
    ])
    .flavor_words(&[FlavorWord::new(3, "Threshold")])
    .card();
