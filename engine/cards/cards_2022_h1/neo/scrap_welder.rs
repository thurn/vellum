// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrap Welder {2}{R}
//! Creature — Goblin Artificer, 3/3
//!
//! {T}, Sacrifice an artifact with mana value X: Return target artifact card with mana value less
//! than X from your graveyard to the battlefield. It gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapWelder
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            mana_value_is_x(),
        ])),
    ]))
    .x_from_cost()
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
        Filter::stat(Stat::ManaValue, Comparison::LessThan, StatValue::X),
    ])))
    .effect(&sequence(&[
        return_to_battlefield(target()),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
