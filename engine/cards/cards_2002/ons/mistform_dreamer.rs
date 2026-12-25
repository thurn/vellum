// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Dreamer {2}{U}
//! Creature — Illusion, 2/1
//!
//! Flying
//! {1}: This creature becomes the creature type of your choice until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformDreamer
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DREAMER: &str = Card::MistformDreamer;

    pub const SCENARIOS: &[Scenario] = &[
        // The chosen type replaces the old one, and both effects of one turn end with it.
        Scenario::new("Mistform Dreamer is only the last type chosen, until end of turn")
            .interaction(&[Card::RagingGoblin])
            .battlefield(
                P0,
                &[DREAMER, Card::Island, Card::Island, Card::RagingGoblin],
            )
            .actions(&[
                ME.activates(DREAMER, 0),
                Resolve,
                ME.chooses_named("Goblin"),
                ME.has_subtype(DREAMER, Subtype::Goblin, true),
                ME.has_subtype(DREAMER, Subtype::Illusion, false),
                ME.activates(DREAMER, 0),
                Resolve,
                ME.chooses_named("Illusion"),
                ME.has_subtype(DREAMER, Subtype::Goblin, false),
                ME.has_subtype(DREAMER, Subtype::Illusion, true),
            ]),
        // A type that no card of the game names takes the old one away as well.
        Scenario::new("Mistform Dreamer is no Illusion while it is a type nothing else is")
            .battlefield(P0, &[Card::Island, Card::Island])
            .permanents(P0, &[Permanent::new(DREAMER).tapped()])
            .actions(&[
                ME.activates(DREAMER, 0),
                Resolve,
                ME.chooses_named("Another creature type"),
                ME.has_subtype(DREAMER, Subtype::Illusion, false),
                advance_to(2, TurnStep::Upkeep),
                ME.has_subtype(DREAMER, Subtype::Illusion, true),
            ]),
    ];
}
