// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Mercy {2}{W}
//! Sorcery
//!
//! Each player chooses a creature type. Destroy all creatures that aren't of a type chosen this
//! way. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarshMercy
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureTypeSparing {
            among: Filter::Types(Types::CREATURE),
        }),
        destroy_without_regeneration(Objects::Those),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Harsh Mercy spares every creature of a type any player chose")
                .interaction(&[Card::RagingGoblin, Card::LlanowarElves])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::RagingGoblin,
                        Card::GrizzlyBears,
                    ],
                )
                .hand(P0, &[Card::HarshMercy])
                .battlefield(P1, &[Card::LlanowarElves])
                .actions(&[
                    ME.casts(Card::HarshMercy),
                    Resolve,
                    ME.chooses_named("Goblin"),
                    THEM.chooses_named("Elf"),
                    ME.controls(Card::RagingGoblin, 1),
                    ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                    THEM.controls(Card::LlanowarElves, 1),
                ]),
        ];
}
