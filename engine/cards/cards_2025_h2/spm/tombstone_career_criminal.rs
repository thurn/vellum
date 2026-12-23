// Generated from the card store by `just card header`: notes go below the end marker.
//! Tombstone, Career Criminal {2}{B}
//! Legendary Creature — Human Villain, 2/2
//!
//! When Tombstone enters, return target Villain card from your graveyard to your hand.
//! Villain spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombstoneCareerCriminal
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Villain),
            SpellCost::Less(1),
        )),
    ])
    .card();
