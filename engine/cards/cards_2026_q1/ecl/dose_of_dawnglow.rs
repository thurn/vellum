// Generated from the card store by `just card header`: notes go below the end marker.
//! Dose of Dawnglow {4}{B}
//! Instant
//!
//! Return target creature card from your graveyard to the battlefield. Then if it isn't your main
//! phase, blight 2. (Put two -1/-1 counters on a creature you control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoseOfDawnglow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Not(&during(
                    Some(Players::You),
                    TurnPoint::Phase(TurnPhase::Main),
                )),
                &Effect::Keyword(&KeywordEffect::Blight {
                    player: Players::You,
                    count: Amount::Fixed(2),
                }),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
