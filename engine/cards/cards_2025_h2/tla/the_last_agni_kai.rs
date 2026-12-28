// Generated from the card store by `just card header`: notes go below the end marker.
//! The Last Agni Kai {1}{R}
//! Instant
//!
//! Target creature you control fights target creature an opponent controls. If the creature the
//! opponent controls is dealt excess damage this way, add that much {R}.
//! Until end of turn, you don't lose unspent red mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The excess damage dealt to the creature the opponent controls.
const EXCESS: Amount = Amount::ExcessDamage(nth_target(1));

pub static CARD: CardDef = Printed::TheLastAgniKai
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            fight(target(), nth_target(1)),
            if_then(
                Condition::Compare(EXCESS, Comparison::AtLeast, Amount::Fixed(1)),
                &Effect::Mana(ManaGain::OfKind {
                    player: Players::You,
                    kind: ManaColor::Red,
                    amount: EXCESS,
                    spent_only: None,
                }),
            ),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Red)),
                    when: When::AsUsual,
                },
                duration: Duration::EndOfTurn,
            },
        ]))])
    .card();
