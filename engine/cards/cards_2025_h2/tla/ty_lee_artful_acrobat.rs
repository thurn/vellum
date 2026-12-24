// Generated from the card store by `just card header`: notes go below the end marker.
//! Ty Lee, Artful Acrobat {2}{R}
//! Legendary Creature — Human Performer, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever Ty Lee attacks, you may pay {1}. When you do, target creature can't block this turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyLeeArtfulAcrobat
    .abilities(&[
        Ability::prowess(),
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
