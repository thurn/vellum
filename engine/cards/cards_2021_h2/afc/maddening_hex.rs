// Generated from the card store by `just card header`: notes go below the end marker.
//! Maddening Hex {1}{R}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player casts a noncreature spell, roll a d6. This Aura deals damage to that
//! player equal to the result. Then attach this Aura to another one of your opponents chosen at
//! random.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaddeningHex
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::casts(
            Players::Enchanted,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            Effect::roll_d(6, &[]),
            Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::ThatMany,
            },
            Effect::Choice(ChoiceEffect::OtherOpponentAtRandom),
            attach_to_player(this(), Players::Chosen),
        ])),
    ])
    .card();
