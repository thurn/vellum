// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctuary Blade {2}
//! Artifact — Equipment
//!
//! As this Equipment becomes attached to a creature, choose a color.
//! Equipped creature gets +2/+0 and has protection from the last chosen color.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctuaryBlade
    .abilities(&[
        Ability::replacing(&Replacement::choose_value_as_attached(
            &creature(),
            ChosenKind::Color,
            None,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddProtection(Protection::ChosenColor),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::SanctuaryBlade;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature has protection from the last color alone, so the first color's removal can
        // target it again.
        Scenario::new("Sanctuary Blade chooses a color again as it moves")
            .battlefield(
                P0,
                &[
                    BLADE,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.activates(BLADE, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                stack(0),
                ME.pt(Prop::Vanilla, 4, 1),
                ME.activates(BLADE, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.pt(Prop::Vanilla, 2, 1),
                ME.pt(Prop::GreenCreature, 4, 2),
            ]),
    ];
}
