// Generated from the card store by `just card header`: notes go below the end marker.
//! Utopia Sprawl {G}
//! Enchantment — Aura
//!
//! Enchant Forest
//! As this Aura enters, choose a color.
//! Whenever enchanted Forest is tapped for mana, its controller adds an additional one mana of the
//! chosen color.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtopiaSprawl
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Forest))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::AttachedTo,
            added: Added::ChosenColor,
            produced: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPRAWL: &str = Card::UtopiaSprawl;
    const GRUMGULLY: &str = Card::GrumgullyTheGenerous;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Utopia Sprawl adds red to the Forest's green mana")
            .interaction(&[GRUMGULLY])
            .battlefield(P0, &[Card::Forest, Card::Plains])
            .hand(P0, &[SPRAWL, GRUMGULLY])
            .library(P0, &[Card::Plains; 3])
            .actions(&[
                ME.casts(SPRAWL),
                Resolve,
                ME.chooses_color(Colors::RED),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(GRUMGULLY),
                Resolve,
                ME.tapped(Card::Forest, 1),
                ME.controls(GRUMGULLY, 1),
            ]),
        Scenario::new("Utopia Sprawl gives the extra mana to the Forest's controller")
            .interaction(&[Card::Bayou, GRUMGULLY])
            .battlefield(P0, &[Card::Bayou])
            .battlefield(P1, &[Card::Forest, Card::Plains])
            .hand(P0, &[SPRAWL])
            .hand(P1, &[GRUMGULLY])
            .actions(&[
                ME.casts(SPRAWL),
                ME.targets(Card::Forest),
                Resolve,
                ME.chooses_color(Colors::RED),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(GRUMGULLY),
                Resolve,
                THEM.controls(GRUMGULLY, 1),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];
}
