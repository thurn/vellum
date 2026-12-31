// Generated from the card store by `just card header`: notes go below the end marker.
//! Agoraphobia {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -5/-0.
//! {2}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread a657208443b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Agoraphobia
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-5, 0)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Codsworth can't move Agoraphobia onto a creature with protection from blue",
    )
    .interaction(&[Card::CodsworthHandyHelper, Card::BloatedToad])
    .battlefield(
        P0,
        &[
            Card::CodsworthHandyHelper,
            Card::BloatedToad,
            Card::Island,
            Card::Island,
        ],
    )
    .hand(P0, &[Card::Agoraphobia])
    .actions(&[
        ME.casts(Card::Agoraphobia),
        Resolve,
        ME.activates(Card::CodsworthHandyHelper, 2),
        ME.targets(Card::BloatedToad),
        Resolve,
        ME.pt(Card::BloatedToad, 2, 2),
        ME.pt(Card::CodsworthHandyHelper, -3, 3),
        ME.has(Zone::Graveyard, Card::Agoraphobia, 0),
    ])];
}
