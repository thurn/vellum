// Generated from the card store by `just card header`: notes go below the end marker.
//! Sméagol, Helpful Guide {1}{B}{G}
//! Legendary Creature — Halfling Horror, 4/2
//!
//! At the beginning of your end step, if a creature died under your control this turn, the Ring
//! tempts you.
//! Whenever the Ring tempts you, target opponent reveals cards from the top of their library until
//! they reveal a land card. Put that card onto the battlefield tapped under your control and the
//! rest into their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmeagolHelpfulGuide
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&ring_tempts(you())),
        Ability::triggered(&Trigger::ring_tempts(Players::You))
            .target(&TargetSpec::opponent())
            .effect(&Effect::RevealUntil {
                player: target_player(),
                filter: Filter::Types(Types::LAND),
                then: Some(&Revealed::new(
                    PutTo::BattlefieldUnderYours { tapped: true },
                    LibraryRest::Graveyard,
                )),
            }),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
