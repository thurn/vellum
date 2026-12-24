// Generated from the card store by `just card header`: notes go below the end marker.
//! Panic Spellbomb {1}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Target creature can't block this turn.
//! When this artifact is put into a graveyard from the battlefield, you may pay {R}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 62df56ea5128, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanicSpellbomb
    .abilities(&[
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{R}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
