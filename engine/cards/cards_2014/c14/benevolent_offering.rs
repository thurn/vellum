// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Offering {3}{W}
//! Instant
//!
//! Choose an opponent. You and that player each create three 1/1 white Spirit creature tokens with
//! flying.
//! Choose an opponent. You gain 2 life for each creature you control and that player gains 2 life
//! for each creature they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

/// "Creatures you control."
static YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

/// "Creatures that player controls."
static THEIRS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::Chosen),
]));

static SPIRITS: Effect = create_tokens(Players::YouAndChosen, &SPIRIT, 3);

static LIFE: Effect = sequence(&[
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Times(2, &Amount::Count(&YOURS)),
    },
    Effect::GainLife {
        player: Players::Chosen,
        amount: Amount::Times(2, &Amount::Count(&THEIRS)),
    },
]);

pub static CARD: CardDef = Printed::BenevolentOffering
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::WithOpponent {
            eligible: Players::EachOpponent,
            then: &SPIRITS,
        }),
        Effect::Choice(ChoiceEffect::WithOpponent {
            eligible: Players::EachOpponent,
            then: &LIFE,
        }),
    ]))])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
