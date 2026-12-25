// Generated from the card store by `just card header`: notes go below the end marker.
//! Incursion Specialist {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! Whenever you cast your second spell each turn, this creature gets +2/+0 until end of turn and
//! can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 922b2909aec2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncursionSpecialist
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
