// Generated from the card store by `just card header`: notes go below the end marker.
//! Estrid's Invocation {2}{U}
//! Enchantment
//!
//! You may have this enchantment enter as a copy of an enchantment you control, except it has "At
//! the beginning of your upkeep, you may exile this enchantment. If you do, return it to the
//! battlefield under its owner's control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EstridsInvocation
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()]),
        Some(ExceptIx::new(0)),
    ))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &exile(this())),
            if_then(if_you_do(), &return_to_battlefield(those())),
        ])),
    ])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
