// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Awakener {6}{G}
//! Creature — Giant Druid, 7/7
//!
//! Trample
//! Vivid — When this creature enters, reveal cards from the top of your library until you reveal X
//! permanent cards, where X is the number of colors among permanents you control. Put any number of
//! those permanent cards onto the battlefield, then put the rest of the revealed cards on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PERMANENTS: Objects = permanents(Filter::Whose(&Players::You));
static COLORS_YOU_CONTROL: Amount = Amount::Distinct(Quality::Color, &YOUR_PERMANENTS);
static PERMANENT_CARD: Filter = Filter::Types(Types::PERMANENT);

pub static CARD: CardDef = Printed::AuroraAwakener
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&Effect::Choice(ChoiceEffect::RevealUntilMatches {
            count: &COLORS_YOU_CONTROL,
            filter: &PERMANENT_CARD,
            take: RevealSelection::AnyMatches,
            shuffle_rest: false,
        }))])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
