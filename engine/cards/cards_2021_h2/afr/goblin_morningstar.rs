// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Morningstar {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has trample.
//! Equip {1}{R}
//! When this Equipment enters, roll a d20.
//! 1—9 | Create a 1/1 red Goblin creature token.
//! 10—20 | Create a 1/1 red Goblin creature token, then attach this Equipment to it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinMorningstar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{1}{R}")),
        when_enters(&Effect::roll_d(
            20,
            &[
                row(1, 9, &[create_tokens(you(), &GOBLIN, 1)]),
                row(
                    10,
                    20,
                    &[create_tokens(you(), &GOBLIN, 1), attach(this(), those())],
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&GOBLIN]);
