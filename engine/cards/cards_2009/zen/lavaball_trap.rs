// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavaball Trap {6}{R}{R}
//! Instant — Trap
//!
//! If an opponent had two or more lands enter the battlefield under their control this turn, you
//! may pay {3}{R}{R} rather than pay this spell's mana cost.
//! Destroy two target lands. Lavaball Trap deals 4 damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaballTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(4),
            },
        ]))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        mana("{3}{R}{R}"),
        &[],
    )])
    .card();
