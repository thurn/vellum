// Generated from the card store by `just card header`: notes go below the end marker.
//! Legolas's Quick Reflexes {G}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Untap target creature. Until end of turn, it gains reach, hexproof, and "Whenever this creature
//! becomes tapped, it deals damage equal to its power to up to one target creature."
// End of the generated card header.
// Provisional (unread f270850d10e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegolassQuickReflexes
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(
                    nth_target(0),
                    &[
                        Modification::AddKeywords(Keywords::REACH.union(Keywords::HEXPROOF)),
                        Modification::grant(0),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .grants(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::This),
        })])
    .card();
