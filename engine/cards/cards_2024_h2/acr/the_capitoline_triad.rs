// Generated from the card store by `just card header`: notes go below the end marker.
//! The Capitoline Triad {10}
//! Legendary Creature — God Artificer, 7/7
//!
//! Those Who Came Before — This spell costs {1} less to cast for each historic card in your
//! graveyard. (Artifacts, legendaries, and Sagas are historic.)
//! Exile any number of historic cards from your graveyard with total mana value 30 or greater: You
//! get an emblem with "Creatures you control have base power and toughness 9/9."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "The Capitoline Triad Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Fixed(9),
            &Amount::Fixed(9),
        )],
    })])],
);

pub static CARD: CardDef = Printed::TheCapitolineTriad
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Historic,
            ))),
        ))
        .on_the_stack(),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter: Filter::Historic,
                other: false,
                measure: Measure::TotalManaValue(30),
            },
        )]))
        .effect(&get_emblem(you(), &EMBLEM)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Those Who Came Before")])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
