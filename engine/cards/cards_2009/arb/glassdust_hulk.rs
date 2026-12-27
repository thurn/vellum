// Generated from the card store by `just card header`: notes go below the end marker.
//! Glassdust Hulk {3}{W}{U}
//! Artifact Creature — Golem, 3/4
//!
//! Whenever another artifact you control enters, this creature gets +1/+1 until end of turn and
//! can't be blocked this turn.
//! Cycling {W/U} ({W/U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_ARTIFACT: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
);

pub static CARD: CardDef = Printed::GlassdustHulk
    .abilities(&[
        Ability::triggered(&ANOTHER_ARTIFACT).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
        Ability::cycling(mana("{W/U}")),
    ])
    .card();
