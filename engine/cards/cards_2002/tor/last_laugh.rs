// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Laugh {2}{B}{B}
//! Enchantment
//!
//! Whenever a permanent other than this enchantment is put into a graveyard from the battlefield,
//! this enchantment deals 1 damage to each creature and each player.
//! When no creatures are on the battlefield, sacrifice this enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastLaugh
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::put_into_graveyard_from(
                    ZoneSet::BATTLEFIELD,
                    vellum_card::Subject::Another(Filter::Any),
                )
            },
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
