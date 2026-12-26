// Generated from the card store by `just card header`: notes go below the end marker.
//! Demilich {U}{U}{U}{U}
//! Creature — Skeleton Wizard, 4/3
//!
//! This spell costs {U} less to cast for each instant and sorcery spell you've cast this turn.
//! Whenever this creature attacks, exile up to one target instant or sorcery card from your
//! graveyard. Copy it. You may cast the copy.
//! You may cast this card from your graveyard by exiling four instant and/or sorcery cards from
//! your graveyard in addition to paying its other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter =
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);

pub static CARD: CardDef = Printed::Demilich
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessManaForEach(&(
                mana("{U}"),
                Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&INSTANT_OR_SORCERY),
                    Span::ThisTurn,
                ),
            )),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[INSTANT_OR_SORCERY, Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                Effect::MayCast {
                    player: you(),
                    card: those(),
                    terms: &CastTerms::PLAIN,
                    free_below: None,
                    copy: true,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ])),
    ])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::exile(4, Zone::Graveyard, INSTANT_OR_SORCERY)],
        enters_with: None,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
