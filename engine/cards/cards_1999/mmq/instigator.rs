// Generated from the card store by `just card header`: notes go below the end marker.
//! Instigator {1}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{B}{B}, {T}, Discard a card: Creatures target player controls attack this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Instigator
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::player())
    .effect(&change_rule(
        &RuleChange {
            players: target_player(),
            // "You" is the player the rule change is for, the target.
            what: Governed::MustAttack(permanents(Filter::All(&[creature(), yours()]))),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
