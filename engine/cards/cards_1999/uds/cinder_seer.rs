// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Seer {3}{R}
//! Creature — Human Wizard, 1/1
//!
//! {2}{R}, {T}: Reveal any number of red cards in your hand. This creature deals X damage to any
//! target, where X is the number of cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CinderSeer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                    filter: Filter::Colors(Colors::RED),
                }),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::ThatMany,
                },
            ])),
    ])
    .card();
