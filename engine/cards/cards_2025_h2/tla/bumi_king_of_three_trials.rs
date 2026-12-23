// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumi, King of Three Trials {5}{G}
//! Legendary Creature — Human Noble Ally, 4/4
//!
//! When Bumi enters, choose up to X, where X is the number of Lesson cards in your graveyard —
//! • Put three +1/+1 counters on Bumi.
//! • Target player scries 3.
//! • Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land.
//! Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Lesson cards in your graveyard".
static LESSONS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &you(),
    Filter::Subtype(Subtype::Lesson),
));

static TRIALS: Modal = Modal::choose(
    ModeCount::up_to(&LESSONS, 3),
    &[
        Mode::new(&add_counters(this(), CounterKind::PlusOne, 3), &[]),
        Mode::new(&scry(target_player(), 3), &[TargetSpec::player()]),
        Mode::new(
            &earthbend(target(), Amount::Fixed(3)),
            &[earthbend_target()],
        ),
    ],
);

pub static CARD: CardDef = Printed::BumiKingOfThreeTrials
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&TRIALS)])
    .card();
