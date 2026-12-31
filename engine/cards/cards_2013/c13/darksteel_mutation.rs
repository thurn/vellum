// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Mutation {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is an Insect artifact creature with base power and toughness 0/1 and has
//! indestructible, and it loses all other abilities, card types, and creature types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelMutation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Insect),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                Modification::LoseAllAbilities,
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Codsworth can't attach a Lion Sash that Darksteel Mutation took reconfigure from",
    )
    .interaction(&[
        Card::LionSash,
        Card::CodsworthHandyHelper,
        Card::VedalkenOrrery,
    ])
    .battlefield(
        P0,
        &[
            Card::CodsworthHandyHelper,
            Card::LionSash,
            Card::VedalkenOrrery,
            Card::Plains,
            Card::Plains,
        ],
    )
    .hand(P0, &[Card::DarksteelMutation])
    .actions(&[
        ME.activates(Card::CodsworthHandyHelper, 2),
        ME.targets(Card::CodsworthHandyHelper),
        ME.casts(Card::DarksteelMutation),
        ME.targets(Card::LionSash),
        Resolve,
        Resolve,
        ME.creature(Card::LionSash, true),
        ME.has(Zone::Graveyard, Card::DarksteelMutation, 0),
        ME.pt(Card::CodsworthHandyHelper, 2, 3),
    ])];
}
