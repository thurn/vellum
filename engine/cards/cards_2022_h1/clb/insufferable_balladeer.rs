// Generated from the card store by `just card header`: notes go below the end marker.
//! Insufferable Balladeer {1}{R}
//! Creature — Dwarf Bard, 2/1
//!
//! Vicious Mockery — When this creature enters, target creature an opponent controls can't block
//! this turn. Goad it. (Until your next turn, that creature attacks each combat if able and attacks
//! a player other than you if able.)
// End of the generated card header.
// Provisional (unread 6bf64ee58c4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsufferableBalladeer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            goad(target()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Vicious Mockery")])
    .card();
