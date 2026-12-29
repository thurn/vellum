// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Summons {5}{G}{G}
//! Instant
//!
//! Choose a creature type. Reveal cards from the top of your library until you reveal X creature
//! cards of the chosen type, where X is the number of creatures you control of that type. Put those
//! cards onto the battlefield, then shuffle the rest of the revealed cards into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_OF_CHOSEN_TYPE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::CreatureType),
]);
static YOUR_CREATURES_OF_CHOSEN_TYPE: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::CreatureType),
]));
static COUNT_OF_CHOSEN_TYPE: Amount = Amount::Count(&YOUR_CREATURES_OF_CHOSEN_TYPE);

pub static CARD: CardDef = Printed::KindredSummons
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        Effect::Choice(ChoiceEffect::RevealUntilMatches {
            count: &COUNT_OF_CHOSEN_TYPE,
            filter: &CREATURE_OF_CHOSEN_TYPE,
            take: RevealSelection::AllMatches,
            shuffle_rest: true,
        }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
