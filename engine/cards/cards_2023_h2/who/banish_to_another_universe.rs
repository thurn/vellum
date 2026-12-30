// Generated from the card store by `just card header`: notes go below the end marker.
//! Banish to Another Universe {4}{W}
//! Enchantment
//!
//! Affinity for historic permanents (This spell costs {1} less to cast for each artifact,
//! legendary, and/or Saga permanent you control.)
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY_FOR_HISTORIC: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Historic,
        yours(),
    ]))));

pub static CARD: CardDef = Printed::BanishToAnotherUniverse
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_HISTORIC),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
