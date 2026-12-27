// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Alliance {2}{R}
//! Instant
//!
//! Escalate {1} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or more —
//! • Creatures target player controls gain trample until end of turn.
//! • Savage Alliance deals 2 damage to target creature.
//! • Savage Alliance deals 1 damage to each creature target opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageAlliance
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &modify(
                        permanents_controlled_by(&const { target_player() }, creature()),
                        &[Modification::AddKeywords(Keywords::TRAMPLE)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::player()],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(permanents_controlled_by(
                            &const { target_player() },
                            creature(),
                        )),
                        amount: Amount::Fixed(1),
                    },
                    &[TargetSpec::opponent()],
                ),
            ],
        )
        .escalating(mana("{1}")),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::SavageAlliance;
    /// The mode printed at `index`, counted from 0.
    const fn mode(index: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Savage Alliance with all three modes may name one opponent twice")
                .hand(P0, &[CARD])
                .battlefield(P0, &[Card::Mountain; 5])
                .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
                .actions(&[
                    ME.casts(CARD),
                    mode(0),
                    mode(1),
                    mode(2),
                    ME.targets_player(THEM),
                    ME.targets(Prop::GreenCreature),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ]),
        ];
}
