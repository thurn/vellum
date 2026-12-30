// Generated from the card store by `just card header`: notes go below the end marker.
//! The Golden Throne {4}
//! Legendary Artifact
//!
//! Arcane Life-support — If you would lose the game, instead exile The Golden Throne and your life
//! total becomes 1.
//! A Thousand Souls Die Every Day — {T}, Sacrifice a creature: Add three mana in any combination of
//! colors.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Replaced, Rewrite};

pub static CARD: CardDef = Printed::TheGoldenThrone
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::LosingGame(you()),
            rewrite: Rewrite::ExileSourceAndSetLife(&Amount::Fixed(1)),
        }),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::sacrifice(creature())]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                3,
            )],
        ),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Arcane Life-support"),
        FlavorWord::new(1, "A Thousand Souls Die Every Day"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THRONE: &str = Card::TheGoldenThrone;
    const ANGEL: &str = Card::ExquisiteArchangel;
    const BOLT: &str = Card::LightningBolt;
    const RECALL: &str = Card::AncestralRecall;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("lethal damage exiles the Throne and leaves its controller at 1 life")
            .interaction(&[BOLT])
            .life(P1, 2)
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &[THRONE])
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(1),
                THEM.has(Zone::Exile, THRONE, 1),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                wins(ME),
            ]),
        Scenario::new("a failed draw lowers a high life total to 1 and causes no second loss")
            .interaction(&[RECALL])
            .life(P0, 12)
            .battlefield(P0, &[THRONE, Card::Island])
            .hand(P0, &[RECALL])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.life(1),
                ME.has(Zone::Exile, THRONE, 1),
                advance_to(1, TurnStep::End),
                ME.life(1),
            ]),
        Scenario::new("a player with the Throne and Exquisite Archangel chooses which one applies")
            .interaction(&[ANGEL, BOLT])
            .life(P1, 2)
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[ANGEL, THRONE])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(THRONE),
                THEM.life(1),
                THEM.controls(ANGEL, 1),
                THEM.has(Zone::Exile, THRONE, 1),
            ]),
    ];
}
