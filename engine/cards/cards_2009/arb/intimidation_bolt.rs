// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidation Bolt {1}{R}{W}
//! Instant
//!
//! Intimidation Bolt deals 3 damage to target creature. Other creatures can't attack this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures": all but the target.
const OTHERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::IntimidationBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(OTHERS),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
