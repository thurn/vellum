// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Order {2}{G}{G}
//! Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals damage to that player equal to
//! the number of nonbasic lands they control.
// End of the generated card header.
// Provisional (unread ffd37eef2bd2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalOrder
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                    ]),
                )),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
