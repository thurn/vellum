// Generated from the card store by `just card header`: notes go below the end marker.
//! Fever Charm {R}
//! Instant
//!
//! Choose one —
//! • Target creature gains haste until end of turn.
//! • Target creature gets +2/+0 until end of turn.
//! • Fever Charm deals 3 damage to target Wizard creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeverCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Wizard),
                ]),
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARM: &str = Card::FeverCharm;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fever Charm cannot be cast with no creature for any mode")
                .battlefield(P0, &[Card::Mountain])
                // The land to play keeps P0's priority open: a player who can only pass is not asked.
                .hand(P0, &[CHARM, Card::Mountain])
                .actions(&[Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: CHARM,
                    available: false,
                })]),
        ];
}
