// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmerwilds Growth {1}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! As this Aura enters, choose a color.
//! Enchanted land is the chosen color.
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of the
//! chosen color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmerwildsGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
        }),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::ChosenColor)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GROWTH: &str = Card::ShimmerwildsGrowth;

    pub const SCENARIOS: &[Scenario] = &[
        // The Plains makes both halves of Lightning Helix's {R}{W} for the player who took it.
        Scenario::new("Shimmerwilds Growth gives its mana to the player who took the land")
            .interaction(&[Card::Annex, Card::LightningHelix])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Plains])
            .hand(P0, &[GROWTH])
            .library(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P1, &[Card::Annex, Card::LightningHelix])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Card::Plains),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.colored(Zone::Battlefield, Card::Plains, Colors::RED),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Annex),
                THEM.targets(Card::Plains),
                Resolve,
                THEM.controls(Card::Plains, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.casts(Card::LightningHelix),
                THEM.targets_player(ME),
                THEM.tapped(Card::Plains, 1),
                THEM.tapped(Card::Island, 0),
                Resolve,
                ME.life(17),
                THEM.life(23),
            ]),
    ];
}
