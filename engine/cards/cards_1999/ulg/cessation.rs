// Generated from the card store by `just card header`: notes go below the end marker.
//! Cessation {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 74019bd11f5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cessation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
