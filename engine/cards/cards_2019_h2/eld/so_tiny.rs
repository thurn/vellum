// Generated from the card store by `just card header`: notes go below the end marker.
//! So Tiny {U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets -2/-0. It gets -6/-0 instead as long as its controller has seven or more
//! cards in their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEVEN: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::ControllerOf(Objects::AttachedTo))),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::SoTiny
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&SEVEN)),
            modifications: &[Modification::ModifyPt(-2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(SEVEN),
            modifications: &[Modification::ModifyPt(-6, 0)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("counts the enchanted creature controller's graveyard")
                .hand(P0, &[Card::SoTiny])
                .battlefield(P0, &[Card::Island])
                .battlefield(P1, &[Prop::GreenCreature])
                .graveyard(P1, &[Card::Forest; 7])
                .actions(&[
                    ME.casts(Card::SoTiny),
                    Resolve,
                    THEM.pt(Prop::GreenCreature, -4, 2),
                ]),
        ];
}
