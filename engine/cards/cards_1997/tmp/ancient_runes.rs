// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Runes {2}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals damage to that player equal to
//! the number of artifacts they control.
// End of the generated card header.
// Provisional (unread f3c47b365d1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientRunes
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::ARTIFACT),
                )),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
