// Generated from the card store by `just card header`: notes go below the end marker.
//! Wesley Crusher, Starfleet Cadet {2}{U}{U}
//! Legendary Creature — Human Officer, 2/2
//!
//! Flash
//! When Wesley Crusher enters, choose two —
//! • Counter target noncreature spell unless its controller pays {2}.
//! • Return target creature with mana value 2 or less to its owner's hand.
//! • Target creature can't be blocked this turn.
//! • Target player draws two cards, then discards two cards.
// End of the generated card header.
// Provisional (unread 608b2c8b8249, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WesleyCrusherStarfleetCadet
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::exactly(2),
            &[
                Mode::new(
                    &unless_its_controller_pays(&counter(target()), mana("{2}")),
                    &[TargetSpec::one(
                        TargetKind::Spell,
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                    )],
                ),
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(2)]),
                    )],
                ),
                Mode::new(
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::BeBlocked(target()),
                            when: When::AsUsual,
                        },
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &sequence(&[draw(target_player(), 2), discard(target_player(), 2)]),
                    &[TargetSpec::player()],
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
