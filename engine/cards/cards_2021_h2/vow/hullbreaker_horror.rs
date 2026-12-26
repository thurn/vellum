// Generated from the card store by `just card header`: notes go below the end marker.
//! Hullbreaker Horror {5}{U}{U}
//! Creature — Kraken Horror, 7/8
//!
//! Flash
//! This spell can't be countered.
//! Whenever you cast a spell, choose up to one —
//! • Return target spell you don't control to its owner's hand.
//! • Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 342dfbae4927, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HullbreakerHorror
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).choosing(&Modal::choose(
            ModeCount::up_to(&Amount::Fixed(1), 2),
            &[
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::Spell,
                        Filter::Not(&Filter::Whose(&Players::You)),
                    )],
                ),
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Not(&Filter::Types(Types::LAND)),
                    )],
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
