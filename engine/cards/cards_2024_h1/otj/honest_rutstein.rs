// Generated from the card store by `just card header`: notes go below the end marker.
//! Honest Rutstein {1}{B}{G}
//! Legendary Creature — Human Warlock, 3/2
//!
//! When Honest Rutstein enters, return target creature card from your graveyard to your hand.
//! Creature spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 251fa52cff47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonestRutstein
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(1),
        )),
    ])
    .card();
