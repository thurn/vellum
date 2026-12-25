// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Impossible {2}{R}
//! Sorcery
//!
//! Exile the top three cards of your library. You may play those cards this turn. At the beginning
//! of the next end step, if any of those cards remain exiled, put them into your graveyard, then
//! create a 0/1 colorless Eldrazi Spawn creature token for each card put into your graveyard this
//! way. Those tokens have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

/// "Each card put into your graveyard this way": one that a replacement effect sent elsewhere
/// is not there.
static PUT_THERE: Objects = Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::GlimpseTheImpossible
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(top_of_library(&Players::You, 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                put_into_graveyard(Objects::Carried),
                create_tokens_arriving(
                    you(),
                    &ELDRAZI_SPAWN,
                    Amount::Count(&PUT_THERE),
                    Arrival::NONE,
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLIMPSE: &str = Card::GlimpseTheImpossible;
    const MOUNTAIN: &str = Card::Mountain;
    const REST: &str = Card::RestInPeace;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A card that Rest in Peace sends back to exile makes no token")
                .interaction(&[REST])
                .hand(P0, &[GLIMPSE])
                .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
                .battlefield(P1, &[REST])
                .library(P0, &[MOUNTAIN; 4])
                .actions(&[
                    ME.casts(GLIMPSE),
                    Resolve,
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has_cards(Zone::Graveyard, 0),
                    ME.has(Zone::Exile, MOUNTAIN, 3),
                    ME.controls("Eldrazi Spawn Token", 0),
                ]),
        ];
}
