// Generated from the card store by `just card header`: notes go below the end marker.
//! Sol'Kanar the Tainted {2}{U}{B}{R}
//! Legendary Creature — Elemental Demon, 5/5
//!
//! At the beginning of your end step, choose one that hasn't been chosen —
//! • Draw a card.
//! • Each opponent loses 2 life and you gain 2 life.
//! • Sol'Kanar deals 3 damage to up to one other target creature or planeswalker.
//! • Exile Sol'Kanar, then return it to the battlefield under an opponent's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static TAINT: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(
            &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )
            .other()],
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

pub static CARD: CardDef = Printed::SolkanarTheTainted
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(&TAINT)])
    .card();
