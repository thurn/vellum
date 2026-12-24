// Generated from the card store by `just card header`: notes go below the end marker.
//! Bola Warrior {1}{R}
//! Creature — Human Spellshaper Warrior, 1/1
//!
//! {R}, {T}, Discard a card: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread bc8a81c83e24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolaWarrior
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(target()),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
