// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerith Rescue Mission {3}{W}
//! Sorcery
//!
//! Choose one —
//! • Take the Elevator — Create three 1/1 colorless Hero creature tokens.
//! • Take 59 Flights of Stairs — Tap up to three target creatures. Put a stun counter on one of
//! them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Aerith Rescue Mission
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::AerithRescueMission
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &HERO, 3), &[])
            .costed(ManaCost::NONE, Some("Take the Elevator")),
        Mode::new(
            &sequence(&[
                Effect::Tap(target()),
                choose(you(), target(), Prompt::new(Purpose::Choose).most(1)),
                add_counters(those(), CounterKind::Stun, 1),
            ]),
            &[TargetSpec::up_to(3, TargetKind::Permanent, creature())],
        )
        .costed(ManaCost::NONE, Some("Take 59 Flights of Stairs")),
    ]))])
    .card()
    .creating(&[&HERO]);
