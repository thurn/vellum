// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Usher {5}{U}
//! Creature — Spirit, 2/3
//!
//! {U}, {T}: Target creature can't be blocked this turn.
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealUsher
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::transmute(mana("{1}{U}{U}")),
    ])
    .card();
