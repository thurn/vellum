// Generated from the card store by `just card header`: notes go below the end marker.
//! Key to the City {2}
//! Artifact
//!
//! {T}, Discard a card: Up to one target creature can't be blocked this turn.
//! Whenever this artifact becomes untapped, you may pay {2}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 5f3e527f66d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeyToTheCity
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
