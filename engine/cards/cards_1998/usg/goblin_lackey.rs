// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Lackey {R}
//! Creature — Goblin, 1/1
//!
//! Whenever this creature deals damage to a player, you may put a Goblin permanent card from your
//! hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 69557e9f80c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinLackey
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Subtype(Subtype::Goblin),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
