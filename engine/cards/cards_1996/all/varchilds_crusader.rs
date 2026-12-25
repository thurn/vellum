// Generated from the card store by `just card header`: notes go below the end marker.
//! Varchild's Crusader {3}{R}
//! Creature — Human Knight, 3/2
//!
//! {0}: This creature can't be blocked this turn except by Walls. Sacrifice this creature at the
//! beginning of the next end step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VarchildsCrusader
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&[
            change_rule(
                &blocked_by(
                    this(),
                    BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
                ),
                Duration::EndOfTurn,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .card();
