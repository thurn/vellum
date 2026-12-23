// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Elves {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! As this creature enters, choose a color.
//! {T}: Add {G}.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionElves
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELVES: &str = Card::QuirionElves;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Quirion Elves taps for the color chosen as it entered")
                .interaction(&[BOLT])
                .battlefield(P0, &[Card::Forest, Card::Forest])
                .hand(P0, &[ELVES, BOLT])
                .library(P0, &[Card::Forest; 2])
                .library(P1, &[Card::Forest; 2])
                .actions(&[
                    ME.casts(ELVES),
                    Resolve,
                    ME.chooses_color(Colors::RED),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.tapped(ELVES, 1),
                    THEM.life(17),
                ]),
        ];
}
