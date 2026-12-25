// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko, Conflicted {B}{R}
//! Legendary Creature — Human Rogue, 2/3
//!
//! At the beginning of your first main phase, choose one that hasn't been chosen and you lose 2
//! life —
//! • Draw a card.
//! • Put a +1/+1 counter on Zuko.
//! • Add {R}.
//! • Exile Zuko, then return him to the battlefield under an opponent's control.
// End of the generated card header.
// Provisional (rulings): `just set debt` says what is left to settle.

use crate::prelude::*;

static CONFLICT: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
        Mode::new(
            &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
            &[],
        ),
        Mode::new(
            &sequence(&[
                exile(this()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: Some(each_opponent()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ]),
            &[],
        ),
    ],
);

pub static CARD: CardDef = Printed::ZukoConflicted
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&lose_life(you(), 2))
            .choosing(&CONFLICT),
    ])
    .card();
