// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Hellkite {6}
//! Artifact Creature — Dragon, 5/5
//!
//! Flying
//! {2}: This creature gets +1/+0 until end of turn.
//! {X}: Destroy each nonland permanent with mana value X whose controller was dealt combat damage
//! by this creature this turn. Activate only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each nonland permanent with mana value X whose controller was dealt combat damage by this
/// creature this turn."
static DOOMED: Filter = Filter::All(&[
    nonland(),
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
    Filter::Whose(&Players::DealtCombatDamageByThisThisTurn),
]);

pub static CARD: CardDef = Printed::SteelHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{X}")))
            .once_each_turn()
            .effect(&destroy(permanents(DOOMED))),
    ])
    .card();
