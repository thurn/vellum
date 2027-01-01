// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Repossession {4}{R}
//! Sorcery
//!
//! Spiteful Repossession deals damage to each opponent who controls more lands than you equal to
//! the difference. Then create a number of Treasure tokens equal to the damage dealt this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const THEIR_LANDS: Amount = Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, land()));
const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::SpitefulRepossession
    .abilities(&[Ability::spell().recipient_first().effect(&sequence(&[
        Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_opponent()),
                Amount::Difference(&THEIR_LANDS, &YOUR_LANDS),
            )],
        }),
        create_tokens_arriving(you(), &TREASURE, Amount::ThatMany, Arrival::NONE),
    ]))])
    .card()
    .creating(&[&TREASURE]);
