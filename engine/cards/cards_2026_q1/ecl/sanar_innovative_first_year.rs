// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanar, Innovative First-Year {2}{U/R}{U/R}
//! Legendary Creature — Goblin Sorcerer, 2/4
//!
//! Vivid — At the beginning of your first main phase, reveal cards from the top of your library
//! until you reveal X nonland cards, where X is the number of colors among permanents you control.
//! For each of those colors, you may exile a card of that color from among the revealed cards. Then
//! shuffle. You may cast the exiled cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PERMANENTS: Objects = permanents(Filter::Whose(&Players::You));
static COLORS_YOU_CONTROL: Amount = Amount::Distinct(Quality::Color, &YOUR_PERMANENTS);
static NONLAND_CARD: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::SanarInnovativeFirstYear
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::RevealUntilMatches {
                    count: &COLORS_YOU_CONTROL,
                    filter: &NONLAND_CARD,
                    take: RevealSelection::OnePerColor(&YOUR_PERMANENTS),
                    shuffle_rest: true,
                }),
                permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
