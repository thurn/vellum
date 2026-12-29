// Generated from the card store by `just card header`: notes go below the end marker.
//! Emet-Selch of the Third Seat {2}{U}{B}
//! Legendary Creature — Elder Wizard, 3/4
//!
//! Spells you cast from your graveyard cost {2} less to cast.
//! Whenever one or more opponents lose life, you may cast target instant or sorcery card from your
//! graveyard. If that spell would be put into your graveyard, exile it instead. Do this only once
//! each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmetSelchOfTheThirdSeat
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::InZone(Zone::Graveyard),
            SpellCost::Less(2),
        )),
        Ability::triggered(&Trigger::opponents_lost_life_together())
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&may_cast_on(
                you(),
                target(),
                &CastTerms::PLAIN.exiled_instead(),
            ))
            .do_only_once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
