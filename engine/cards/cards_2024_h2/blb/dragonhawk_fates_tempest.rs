// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonhawk, Fate's Tempest {3}{R}{R}
//! Legendary Creature — Bird Dragon, 5/5
//!
//! Flying
//! Whenever Dragonhawk enters or attacks, exile the top X cards of your library, where X is the
//! number of creatures you control with power 4 or greater. You may play those cards until your
//! next end step. At the beginning of your next end step, Dragonhawk deals 2 damage to each
//! opponent for each of those cards that are still exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);
static BIG_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    yours(),
    power_at_least(4),
])));

pub static CARD: CardDef = Printed::DragonhawkFatesTempest
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&sequence(&[
            exile(top_of_library_amount(&Players::You, &BIG_CREATURES)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next()).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Times(2, &Amount::Count(&Objects::Carried)),
            },
        ),
    ])
    .card();
