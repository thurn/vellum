// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Hierarch {G}
//! Creature — Human Druid, 0/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {T}: Add {G}, {W}, or {U}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NobleHierarch
    .abilities(&[
        Ability::exalted(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HIERARCH: &str = Card::NobleHierarch;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Noble Hierarch's exalted pumps Balduvian Bears attacking alone")
                .battlefield(P0, &[HIERARCH, BEARS])
                .library(P0, &[Card::Forest])
                .library(P1, &[Card::Forest])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::DeclareAttackers),
                    stack(1),
                    Resolve,
                    ME.pt(BEARS, 3, 3),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(17),
                ]),
        ];
}
