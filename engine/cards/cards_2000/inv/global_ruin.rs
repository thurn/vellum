// Generated from the card store by `just card header`: notes go below the end marker.
//! Global Ruin {4}{W}
//! Sorcery
//!
//! Each player chooses from the lands they control a land of each basic land type, then sacrifices
//! the rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: [Filter; 5] = [
    Filter::Subtype(Subtype::Plains),
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Mountain),
    Filter::Subtype(Subtype::Forest),
];

pub static CARD: CardDef = Printed::GlobalRuin
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach {
            players: Players::EachPlayer,
            zone: Zone::Battlefield,
            among: &LANDS,
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        Effect::Sacrifice(Objects::ExceptThose(&permanents(land()))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Global Ruin lets a dual land fill two of its types")
                .interaction(&[Card::Taiga])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .battlefield(P1, &[Card::Forest, Card::Taiga, Card::Island, Card::Island])
                .hand(P0, &[Card::GlobalRuin])
                .actions(&[
                    ME.casts(Card::GlobalRuin),
                    Resolve,
                    THEM.picks(Card::Taiga),
                    ME.controls(Card::Plains, 1),
                    ME.has(Zone::Graveyard, Card::Plains, 4),
                    THEM.controls(Card::Taiga, 1),
                    THEM.controls(Card::Island, 1),
                    THEM.controls(Card::Forest, 0),
                ]),
        ];
}
