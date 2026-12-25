// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodthorn Flail {B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Equip—Pay {3} or discard a card.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodthornFlail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip_for(Cost::of_parts(&[CostPart::OneOf(&[
            Cost::mana(mana("{3}")),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        ])])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Both halves of "Pay {3} or discard a card" can be paid, and the player takes the
        // discard: the three Swamps stay untapped.
        Scenario::new("Bloodthorn Flail equips by discarding a card")
            .battlefield(
                P0,
                &[
                    Card::BloodthornFlail,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.activates(Card::BloodthornFlail, 1),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.tapped(Card::Swamp, 0),
            ]),
    ];
}
