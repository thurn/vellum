// Generated from the card store by `just card header`: notes go below the end marker.
//! Infantry Shield {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature has menace and mobilize X, where X is its power. (Whenever it attacks, create
//! X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the
//! next end step.)
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

static GRANTED_MOBILIZE: [Ability; 1] = [Ability::mobilize(&Effect::Keyword(
    &KeywordEffect::Mobilize {
        count: Amount::Power(Objects::This),
        token: &WARRIOR,
    },
))];

pub static CARD: CardDef = Printed::InfantryShield
    .grants(&GRANTED_MOBILIZE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::MENACE),
                Modification::Grant(GrantIx::new(0)),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&WARRIOR]);
