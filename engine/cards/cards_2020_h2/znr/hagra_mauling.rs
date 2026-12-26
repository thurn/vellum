// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagra Mauling {2}{B}{B}
//! Instant
//!
//! This spell costs {1} less to cast if an opponent controls no basic lands.
//! Destroy target creature.
//!
//! Hagra Broodpit
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The fewest basic lands any opponent controls.
const FEWEST_BASICS: Amount = Amount::Fewest(
    Players::EachOpponent,
    &Amount::Count(&permanents(Filter::All(&[
        land(),
        Filter::Supertypes(Supertypes::BASIC),
        yours(),
    ]))),
);

pub static CARD: CardDef = card_with_shape(
    Card::HagraMauling,
    PrintedShape::HagraMauling,
    &[
        Printed::HagraMauling.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::Less(1),
            ))
            .on_the_stack()
            .only_if(&Condition::Compare(
                FEWEST_BASICS,
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
        ]),
        Printed::HagraBroodpit.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
