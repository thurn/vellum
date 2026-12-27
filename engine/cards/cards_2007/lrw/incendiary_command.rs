// Generated from the card store by `just card header`: notes go below the end marker.
//! Incendiary Command {3}{R}{R}
//! Sorcery
//!
//! Choose two —
//! • Incendiary Command deals 4 damage to target player or planeswalker.
//! • Incendiary Command deals 2 damage to each creature.
//! • Destroy target nonbasic land.
//! • Each player discards all the cards in their hand, then draws that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncendiaryCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &deal_damage_to_any_target(4),
                &[TargetSpec::one(
                    TargetKind::PermanentOrPlayer,
                    Filter::Types(Types::PLANESWALKER),
                )],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(creature())),
                    amount: Amount::Fixed(2),
                },
                &[],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(nonbasic_land())],
            ),
            Mode::new(
                &sequence(&[
                    discard_cards(hand_of(&each_player())),
                    for_each_player(
                        each_player(),
                        &Effect::Draw {
                            player: Players::ThatPlayer,
                            count: Amount::DiscardedThisWayBy(Players::ThatPlayer),
                        },
                    ),
                ]),
                &[],
            ),
        ],
    ))])
    .card();
