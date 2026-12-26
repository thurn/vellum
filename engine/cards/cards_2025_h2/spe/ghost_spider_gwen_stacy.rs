// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Spider, Gwen Stacy {3}{R}{R}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever Ghost-Spider attacks, she deals X damage to defending player, where X is the number of
//! attacking creatures.
// End of the generated card header.
// Provisional (unread 6f0bcc4887b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostSpiderGwenStacy
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&Effect::DealDamage {
            to: Recipients::Players(defending_player()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
