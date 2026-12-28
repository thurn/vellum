// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Guidance {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional {G} for each Elf
//! on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An additional {G} for each Elf on the battlefield": every player's Elves.
static GREEN_FOR_EACH_ELF: ManaChange = ManaChange::adds(
    Tapped::AttachedTo,
    Added::Counted(
        ManaColor::Green,
        &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
    ),
);

pub static CARD: CardDef = Printed::ElvishGuidance
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&GREEN_FOR_EACH_ELF),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The Island makes {U} of its own and {G} for each player's Elf, and the player who taps it
        // adds all of it: that pays {1}{G} and leaves one {G}.
        Scenario::new("an opponent's enchanted Island adds {G} for each player's Elf")
            .interaction(&[Card::ElvishWarrior])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            // Tapped, so that it has no attack to decide on.
            .permanents(P0, &[Permanent::new(Card::ElvishWarrior).tapped()])
            .hand(P0, &[Card::ElvishGuidance])
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Card::Island, Card::ElvishWarrior])
            .hand(P1, &[Prop::GreenCreature])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::ElvishGuidance),
                ME.targets(Card::Island),
                Resolve,
                ME.has(Zone::Battlefield, Card::ElvishGuidance, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::GreenCreature),
                THEM.tapped(Card::Island, 1),
                THEM.mana(ManaColor::Green, 1),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
