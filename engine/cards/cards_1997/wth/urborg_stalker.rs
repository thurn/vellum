// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Stalker {3}{B}
//! Creature — Horror, 2/4
//!
//! At the beginning of each player's upkeep, if that player controls a nonblack, nonland permanent,
//! this creature deals 1 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgStalker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[
                        Filter::Not(&Filter::Colors(Colors::BLACK)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ]),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
