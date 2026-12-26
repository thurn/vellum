// Generated from the card store by `just card header`: notes go below the end marker.
//! Antagonist Incorporator {1}{W}
//! Artifact Creature — Borg, 2/3
//!
//! Artifact creatures you control have "Whenever this creature deals combat damage to a player, you
//! may pay {1}. If you do, create a 1/1 colorless Borg artifact creature token."
// End of the generated card header.
// Provisional (unread fc2aeaf1f92f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Antagonist Incorporator
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::AntagonistIncorporator
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &BORG, 1)),
        ])),
    ])
    .card()
    .creating(&[&BORG]);
