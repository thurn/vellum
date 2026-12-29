// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuroki, Thief of Talents {4}{B}
//! Legendary Creature — Spirit, 4/4
//!
//! Menace
//! At the beginning of your end step, target opponent may draw four cards. If they do, look at that
//! player's hand and you may cast a spell from their hand without paying its mana cost. If they
//! don't, put two +1/+1 counters on Kuroki.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KurokiThiefOfTalents
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may(target_player(), &draw(target_player(), 4)),
                if_else(
                    if_you_do(),
                    &sequence(&[
                        look_at(you(), hand_of(&target_player())),
                        may_cast_free(you(), cards_in(Zone::Hand, &target_player(), Filter::Any)),
                    ]),
                    &add_counters(this(), CounterKind::PlusOne, 2),
                ),
            ])),
    ])
    .card();
