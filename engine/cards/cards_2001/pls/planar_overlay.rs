// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Overlay {2}{U}
//! Sorcery
//!
//! Each player chooses a land they control of each basic land type. Return those lands to their
//! owners' hands.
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

pub static CARD: CardDef = Printed::PlanarOverlay
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach {
            players: Players::EachPlayer,
            zone: Zone::Battlefield,
            among: &LANDS,
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Planar Overlay returns one land of each type at once")
                .interaction(&[Card::Taiga])
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .battlefield(P1, &[Card::Forest, Card::Taiga])
                .hand(P0, &[Card::PlanarOverlay])
                .actions(&[
                    ME.casts(Card::PlanarOverlay),
                    Resolve,
                    THEM.picks(Card::Taiga),
                    ME.controls(Card::Island, 2),
                    ME.has(Zone::Hand, Card::Island, 1),
                    THEM.has(Zone::Hand, Card::Taiga, 1),
                    THEM.controls(Card::Forest, 1),
                ]),
        ];
}
