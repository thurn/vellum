// Generated from the card store by `just card header`: notes go below the end marker.
//! Oko, the Trickster {4}{G}{U}
//! Legendary Planeswalker — Oko, loyalty 4
//!
//! +1: Put two +1/+1 counters on up to one target creature you control.
//! 0: Until end of turn, Oko becomes a copy of target creature you control. Prevent all damage that
//! would be dealt to him this turn.
//! −7: Until end of turn, each creature you control has base power and toughness 10/10 and gains
//! trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkoTheTrickster
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                become_copy(this(), target(), Duration::EndOfTurn),
                prevent_damage(
                    Recipients::Permanents(this()),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    false,
                ),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
