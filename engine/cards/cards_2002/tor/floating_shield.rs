// Generated from the card store by `just card header`: notes go below the end marker.
//! Floating Shield {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a color.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
//! Sacrifice this Aura: Target creature gains protection from the chosen color until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloatingShield
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::ChosenColor,
                SparedAuras::This,
            ))],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::SourceChosenColor)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The color is read from the Aura that was sacrificed as the cost, with no other card in
        // the game that asks what a permanent chose.
        Scenario::new("sacrificing Floating Shield protects a creature from its chosen color")
            .interaction(&[Card::Pyroclasm])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::FloatingShield, Card::Pyroclasm])
            .actions(&[
                ME.casts(Card::FloatingShield),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.activates(Card::FloatingShield, 3),
                Resolve,
                ME.casts(Card::Pyroclasm),
                Resolve,
                ME.has(Zone::Battlefield, Card::GrizzlyBears, 1),
            ]),
    ];
}
