// Generated from the card store by `just card header`: notes go below the end marker.
//! Higure, the Still Wind {3}{U}{U}
//! Legendary Creature — Human Ninja, 3/4
//!
//! Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card
//! onto the battlefield from your hand tapped and attacking.)
//! Whenever Higure deals combat damage to a player, you may search your library for a Ninja card,
//! reveal it, put it into your hand, then shuffle.
//! {2}: Target Ninja creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 8cfe32156a73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HigureTheStillWind
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
            you(),
            &search(you(), Filter::Subtype(Subtype::Ninja), Found::RevealToHand),
        )),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Ninja),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
