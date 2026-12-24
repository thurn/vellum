// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Burning Alive {4}{R}{R}
//! Enchantment Creature — Nightmare, 4/4
//!
//! When this creature enters, it deals 4 damage to each opponent.
//! Delirium — Whenever a source you control deals noncombat damage to an opponent, if there are
//! four or more card types among cards in your graveyard, this creature deals that amount of damage
//! to target creature that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::FearOfBurningAlive
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(4),
        }),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Carried,
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
