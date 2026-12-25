// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Thor {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may discard a card. If you do, draw two cards.
//! II — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control.
//! III — Target creature you control deals damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (unread 2d56b940a26b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriginOfThor
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::chapter(2).effect(&grant_trigger(3)),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&damage_from(
                target(),
                &Recipients::Players(each_opponent()),
                Amount::Power(target()),
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).until(Duration::EndOfTurn))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();
