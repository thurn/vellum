// Generated from the card store by `just card header`: notes go below the end marker.
//! Gemini Engine {6}
//! Artifact Creature — Construct, 3/4
//!
//! Whenever this creature attacks, create a colorless Construct artifact creature token named Twin
//! that's attacking. Its power is equal to this creature's power and its toughness is equal to this
//! creature's toughness. Sacrifice the token at end of combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWIN: CardDef = unprinted_token(
    "Twin",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Construct]),
    Colors::NONE,
    Some((0, 0)),
)
.card();

pub static CARD: CardDef = Printed::GeminiEngine
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::Bring(Bring::TokenWithSizeArriving {
                token: &TWIN,
                power: &Amount::Power(Objects::This),
                toughness: &Amount::Toughness(Objects::This),
                arrival: &Arrival::attacking(Players::EachOpponent),
            }),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&TWIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Gemini Engine's Twin attacks with its size")
            .battlefield(P0, &[Card::GeminiEngine])
            .actions(&[
                ME.attacks_with(Card::GeminiEngine),
                Resolve,
                ME.token_pt("Twin", 3, 4),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
                ME.controls("Twin", 0),
            ])];
}
