// Generated from the card store by `just card header`: notes go below the end marker.
//! Coward {1}{R}
//! Sorcery
//!
//! Target creature can't block this turn and becomes a Coward in addition to its other types until
//! end of turn.
//! Time travel.
//!
//! Killer {2}{R}{R}
//! Sorcery
//!
//! Killer deals 3 damage to target creature and each other creature that shares a creature type
//! with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature and each other creature that shares a creature type with it."
const KIN: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesCreatureTypeWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::CowardKiller,
    PrintedShape::Coward,
    &[
        Printed::Coward.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Coward)],
                    Duration::EndOfTurn,
                ),
                time_travel(),
            ]))]),
        Printed::Killer.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(KIN),
                amount: Amount::Fixed(3),
            })]),
    ],
);
