// Generated from the card store by `just card header`: notes go below the end marker.
//! Drag to the Roots {2}{B}{G}
//! Instant
//!
//! Delirium — This spell costs {2} less to cast as long as there are four or more card types among
//! cards in your graveyard.
//! Destroy target nonland permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragToTheRoots
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
