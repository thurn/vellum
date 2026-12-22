// Generated from the card store by `just card header`: notes go below the end marker.
//! Rayblade Trooper {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white
//! Human Soldier creature token.
//! Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 4018f1d9eebe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rayblade Trooper
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::RaybladeTrooper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .casting(&[CastingOption::Warp(mana("{1}{W}"))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
