// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Survivor {1}{U}
//! Creature — Human Warrior, 1/3
//!
//! Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn and can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (unread 8a522204fb4d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningSurvivor
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
