// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of the Burrow {3}{W}{W}
//! Sorcery
//!
//! Choose up to five {P} worth of modes. You may choose the same mode more than once.
//! {P} — Create a 1/1 white Rabbit creature token.
//! {P}{P} — Exile target nonland permanent. Its controller draws a card.
//! {P}{P}{P} — Return target permanent card with mana value 3 or less from your graveyard to the
//! battlefield with an indestructible counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::RABBIT;

const PERMANENT_CARD_OF_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
    yours(),
]);

static MODAL: Modal = Modal::choose(
    ModeCount::pawprints(5),
    &[
        Mode::new(&create_tokens(you(), &RABBIT, 1), &[]).pawprints(1),
        Mode::new(
            &sequence(&[exile(target()), draw(its_controller(), 1)]),
            &[TargetSpec::one(TargetKind::Permanent, nonland())],
        )
        .pawprints(2),
        Mode::new(
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[(CounterKind::Indestructible, Amount::Fixed(1))],
                changed: &[],
            }),
            &[TargetSpec::graveyard_card(PERMANENT_CARD_OF_YOURS)],
        )
        .pawprints(3),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::SeasonOfTheBurrow
    .abilities(&[Ability::modal(&MODAL)])
    .card()
    .creating(&[&RABBIT]);
