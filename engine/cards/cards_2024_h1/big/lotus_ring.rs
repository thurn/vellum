// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Ring {3}
//! Artifact — Equipment
//!
//! Indestructible
//! Equipped creature gets +3/+3 and has vigilance and "{T}, Sacrifice this creature: Add three mana
//! of any one color."
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusRing
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::grant(0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RING: &str = Card::LotusRing;
    const CREATURE: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A tapped equipped creature cannot activate the Ring's mana ability")
                .permanents(
                    P0,
                    &[
                        Permanent::new(RING),
                        Permanent::new(CREATURE).tapped(),
                        Permanent::new(Card::Plains),
                        Permanent::new(Card::Plains),
                        Permanent::new(Card::Plains),
                    ],
                )
                .actions(&[
                    ME.activates(RING, 1),
                    Resolve,
                    ME.pt(CREATURE, 5, 4),
                    ME.can_activate(CREATURE, false),
                ]),
        ];
}
