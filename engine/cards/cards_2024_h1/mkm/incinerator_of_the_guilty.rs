// Generated from the card store by `just card header`: notes go below the end marker.
//! Incinerator of the Guilty {4}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, you may collect evidence X. When you do,
//! this creature deals X damage to each creature and planeswalker that player controls. (To collect
//! evidence X, exile cards with total mana value X or greater from your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncineratorOfTheGuilty
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_collect_evidence_x(),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            )),
            amount: Amount::Carried,
        }),
    ])
    .card();
