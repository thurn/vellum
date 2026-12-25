// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmogrant's Crown {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature dies, draw a card.
//! Equip {2} or {B}
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransmograntsCrown
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&draw(you(), 1)),
        Ability::equip_for(Cost::of_parts(&[CostPart::OneOf(&[
            Cost::mana(mana("{2}")),
            Cost::mana(mana("{B}")),
        ])])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWN: &str = Card::TransmograntsCrown;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "equipping for {B} gives +2/+0 and the equipped creature's death draws a card",
    )
    .battlefield(P0, &[CROWN, Prop::Vanilla, Card::Swamp])
    .battlefield(P1, &[Prop::Vanilla])
    .library(P0, &[Card::Island])
    .actions(&[
        ME.activates(CROWN, 2),
        Resolve,
        ME.pt(Prop::Vanilla, 4, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.has_cards(Zone::Hand, 1),
    ])];
}
