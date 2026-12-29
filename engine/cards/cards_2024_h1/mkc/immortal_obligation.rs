// Generated from the card store by `just card header`: notes go below the end marker.
//! Immortal Obligation {1}{W}
//! Instant
//!
//! Return target creature card from an opponent's graveyard to the battlefield under their control
//! with a duty counter on it. For as long as that creature has a duty counter on it, it is goaded,
//! can't attack you or a permanent you control, and can't block creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHILE_IT_HAS_A_DUTY_COUNTER: Duration = Duration::WhileAffectedHas(CounterKind::Duty);

pub static CARD: CardDef = Printed::ImmortalObligation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(Players::OwnerOf(target())),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Duty, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::GoadedMatching(Objects::Those),
                    when: When::AsUsual,
                },
                WHILE_IT_HAS_A_DUTY_COUNTER,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::AttackYouOrYourPermanents(Objects::Those),
                    when: When::Never,
                },
                WHILE_IT_HAS_A_DUTY_COUNTER,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksOnly {
                        blockers: Objects::Those,
                        attackers: &Filter::Not(&Filter::Whose(&Players::You)),
                    },
                    when: When::AsUsual,
                },
                WHILE_IT_HAS_A_DUTY_COUNTER,
            ),
        ]))])
    .card();
