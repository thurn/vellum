// Generated from the card store by `just card header`: notes go below the end marker.
//! Netter en-Dal {W}
//! Creature — Human Spellshaper, 1/1
//!
//! {W}, {T}, Discard a card: Target creature can't attack this turn.
// End of the generated card header.
// Provisional (unread 8be4427eb6f1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetterEnDal
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: target(),
                unless_defender_controls: None,
            },
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
