// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravaging Blaze {X}{R}{R}
//! Instant
//!
//! Ravaging Blaze deals X damage to target creature.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard,
//! Ravaging Blaze also deals X damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagingBlaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &Effect::DealDamage {
                to: Recipients::Both(Players::ControllerOf(target()), target()),
                amount: Amount::X,
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
        ))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLAZE: &str = Card::RavagingBlaze;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with spell mastery the creature's controller is dealt X damage too")
            .battlefield(P0, &[Card::Mountain; 5])
            .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
            .hand(P0, &[BLAZE])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(3),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(17),
            ]),
        Scenario::new("with one instant in the graveyard only the creature is dealt damage")
            .battlefield(P0, &[Card::Mountain; 5])
            .graveyard(P0, &[Prop::Instant])
            .hand(P0, &[BLAZE])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(3),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(20),
            ]),
    ];
}
