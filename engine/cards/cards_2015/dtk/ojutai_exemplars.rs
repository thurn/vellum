// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai Exemplars {2}{W}{W}
//! Creature — Human Monk, 4/4
//!
//! Whenever you cast a noncreature spell, choose one —
//! • Tap target creature.
//! • This creature gains first strike and lifelink until end of turn.
//! • Exile this creature, then return it to the battlefield tapped under its owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
    Mode::new(
        &modify(
            this(),
            &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        ),
        &[],
    ),
    Mode::new(
        &sequence(&[
            exile(this()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: true,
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
]);

pub static CARD: CardDef = Printed::OjutaiExemplars
    .abilities(&[Ability::triggered(&Trigger::casts(Players::You, noncreature())).choosing(&MODAL)])
    .card();
