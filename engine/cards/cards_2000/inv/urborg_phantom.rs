// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Phantom {2}{B}
//! Creature — Spirit Minion, 3/1
//!
//! This creature can't block.
//! {U}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
// End of the generated card header.
// Provisional (unread 062155a1f146, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgPhantom
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::All,
            None,
            PreventSide::ToAndBy,
            true,
        )),
    ])
    .card();
