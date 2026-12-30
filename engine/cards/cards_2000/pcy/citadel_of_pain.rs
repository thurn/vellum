// Generated from the card store by `just card header`: notes go below the end marker.
//! Citadel of Pain {2}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, this enchantment deals X damage to that player,
//! where X is the number of untapped lands they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitadelOfPain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
                )),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
