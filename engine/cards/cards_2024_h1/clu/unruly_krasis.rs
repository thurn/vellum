// Generated from the card store by `just card header`: notes go below the end marker.
//! Unruly Krasis {1}{G}{U}
//! Creature — Shark Octopus Lizard, 4/4
//!
//! Trample
//! Whenever this creature attacks, you may have the base power and toughness of another target
//! creature you control become X/X until end of turn, where X is this creature's power.
//! {3}{G}{U}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnrulyKrasis
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::SetBasePt(
                        &Amount::Power(Objects::This),
                        &Amount::Power(Objects::This),
                    )],
                    Duration::EndOfTurn,
                ),
            )),
        Ability::activated(Cost::mana(mana("{3}{G}{U}"))).effect(&Effect::Adapt(3)),
    ])
    .card();
