// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Charm {W}{B}
//! Instant
//!
//! Choose one —
//! • Return target creature you control and all Auras you control attached to it to their owner's
//!   hand.
//! • Destroy target creature and you lose life equal to its toughness.
//! • Return target creature card with mana value 1 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(Objects::And(
                &target(),
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::Whose(&Players::You),
                    Filter::AttachedTo(&target()),
                ])),
            )),
            &[TargetSpec::permanent(creature_you_control())],
        ),
        Mode::new(
            &sequence(&[
                destroy(target()),
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Toughness(target()),
                },
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &put_onto_battlefield(&onto_battlefield_under(target(), you())),
            &[TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                mana_value_at_most(1),
                Filter::Whose(&Players::You),
            ]))],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
