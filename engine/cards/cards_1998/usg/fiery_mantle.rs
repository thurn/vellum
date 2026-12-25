// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Mantle {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {R}: Enchanted creature gets +1/+0 until end of turn.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread f6e18a5c96f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
