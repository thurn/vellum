// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuriko, the Tiger's Shadow {1}{U}{B}
//! Legendary Creature — Human Ninja, 1/3
//!
//! Commander ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this
//! card onto the battlefield from your hand or the command zone tapped and attacking.)
//! Whenever a Ninja you control deals combat damage to a player, reveal the top card of your
//! library and put that card into your hand. Each opponent loses life equal to that card's mana
//! value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::YurikoTheTigersShadow
    .abilities(&[
        Ability::commander_ninjutsu(mana("{U}{B}")),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Ninja),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .recipient_first()
        .effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::ManaValue(those()),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
