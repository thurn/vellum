// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Shadow {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has haste and "At the beginning of your upkeep, destroy this creature. Reveal
//! cards from the top of your library until you reveal a creature card. Put that card onto the
//! battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the
//! bottom of your library in a random order."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static REVEALED: Revealed = Revealed::new(
    PutTo::Battlefield { tapped: false },
    LibraryRest::Bottom(LibraryOrder::Random),
);

pub static CARD: CardDef = Printed::ShiftingShadow
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            destroy(this()),
            reveal_until_then(you(), creature(), &REVEALED),
            attach(Objects::Granter, Objects::LastOfThose),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHADOW: &str = Card::ShiftingShadow;
    const BEAR: &str = Prop::GreenCreature;
    const SAMBAR: &str = Prop::Vanilla;
    const BOARD: &[&str] = &[Card::Mountain, Card::Mountain, Card::Mountain, BEAR];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shifting Shadow moves to the creature revealed past a land")
            .hand(P0, &[SHADOW])
            .battlefield(P0, BOARD)
            .library(P0, &[Card::Forest, Card::Forest, SAMBAR])
            .actions(&[
                ME.casts(SHADOW),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, BEAR, 1),
                ME.controls(SAMBAR, 1),
                ME.controls(SHADOW, 1),
            ]),
        Scenario::new("Shifting Shadow goes to the graveyard when no creature is revealed")
            .hand(P0, &[SHADOW])
            .battlefield(P0, BOARD)
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(SHADOW),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, SHADOW, 1),
            ]),
    ];
}
