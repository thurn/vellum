// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of the Blessed Graf {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! At the beginning of your end step, create X 1/1 white Spirit creature tokens with flying, where
//! X is the number of opponents who control more lands than you.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

/// "Lands you control", counted as each player in turn.
static LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::PriestOfTheBlessedGraf
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &SPIRIT,
                Amount::PlayersWithMore(Players::EachOpponent, &Amount::Count(&LANDS)),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
