// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Expulsion {2}{U}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Choose one or both —
//! • Return target spell or creature to its owner's hand.
//! • Brutal Expulsion deals 2 damage to target creature or planeswalker. If that creature or
//! planeswalker would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrutalExpulsion
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::SpellOrPermanent,
                    Filter::AnyOf(&[Filter::InZone(Zone::Stack), Filter::Types(Types::CREATURE)]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                    exile_instead_if_dies_this_turn(target()),
                ]),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
