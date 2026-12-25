// Generated from the card store by `just card header`: notes go below the end marker.
//! Locutus of Borg {1}{W}{U}{B}
//! Legendary Artifact Creature — Borg, 3/3
//!
//! Lifelink
//! Artifact creatures you control have "Whenever this creature deals combat damage to a player,
//! create a 1/1 colorless Borg artifact creature token."
// End of the generated card header.
// Provisional (unread 81520eb9cfec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Locutus of Borg
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::LocutusOfBorg
    .keywords(Keywords::LIFELINK)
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
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &BORG,
            1,
        )),
    ])
    .card()
    .creating(&[&BORG]);
