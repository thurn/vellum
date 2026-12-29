// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyse Hext {1}{W}{U}
//! Legendary Creature — Human Rebel Monk, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Noncreature spells you cast cost {1} less to cast.
//! As long as you've cast two or more noncreature spells this turn, Lyse Hext has double strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LyseHext
    .abilities(&[
        Ability::prowess(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&Filter::Not(&Filter::Types(Types::CREATURE))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
