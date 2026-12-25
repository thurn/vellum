// Generated from the card store by `just card header`: notes go below the end marker.
//! The End {2}{B}{B}
//! Instant
//!
//! This spell costs {2} less to cast if your life total is 5 or less.
//! Exile target creature or planeswalker. Search its controller's graveyard, hand, and library for
//! any number of cards with the same name as that permanent and exile them. That player shuffles,
//! then draws a card for each card exiled from their hand this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEnd
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(5),
        )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ])))
            .effect(&sequence(&[
                exile(target()),
                search_zones(
                    you(),
                    &Players::ControllerOf(target()),
                    &[Zone::Graveyard, Zone::Hand, Zone::Library],
                    Filter::SameNameAs(&target()),
                    Found::ExileCounting { from: Zone::Hand },
                ),
                Effect::Draw {
                    player: Players::ControllerOf(target()),
                    count: Amount::ThatMany,
                },
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
