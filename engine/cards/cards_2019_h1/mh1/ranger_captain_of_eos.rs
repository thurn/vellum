// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger-Captain of Eos {1}{W}{W}
//! Creature — Human Soldier Ranger, 3/3
//!
//! When this creature enters, you may search your library for a creature card with mana value 1 or
//! less, reveal it, put it into your hand, then shuffle.
//! Sacrifice this creature: Your opponents can't cast noncreature spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangerCaptainOfEos
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(1)]),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&change_rule(
            &RuleChange {
                players: Players::EachOpponent,
                what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
