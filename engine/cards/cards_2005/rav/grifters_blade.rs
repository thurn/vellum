// Generated from the card store by `just card header`: notes go below the end marker.
//! Grifter's Blade {3}
//! Artifact — Equipment
//!
//! Flash
//! As this Equipment enters, choose a creature you control it could be attached to. If you do, it
//! enters attached to that creature.
//! Equipped creature gets +1/+1.
//! Equip {1}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GriftersBlade
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_attached_to_chosen(&Filter::Types(
            Types::CREATURE,
        ))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::GriftersBlade;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Grifter's Blade enters attached to the creature chosen for it")
            .hand(P0, &[BLADE])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(BLADE),
                Resolve,
                ME.picks(Prop::GreenCreature),
                ME.pt(Prop::GreenCreature, 3, 3),
                stack(0),
            ]),
        // Protection from artifacts rules out the only creature.
        Scenario::new("Grifter's Blade enters unattached with no creature it could be attached to")
            .interaction(&[Card::TelJiladFallen])
            .hand(P0, &[BLADE])
            .battlefield(
                P0,
                &[
                    Card::TelJiladFallen,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(BLADE),
                Resolve,
                ME.controls(BLADE, 1),
                ME.pt(Card::TelJiladFallen, 3, 1),
            ]),
    ];
}
