// Generated from the card store by `just card header`: notes go below the end marker.
//! Exalted Flamer of Tzeentch {2}{U}{R}
//! Creature — Demon, 2/4
//!
//! Sorcerous Inspiration — At the beginning of your upkeep, return an instant or sorcery card at
//! random from your graveyard to your hand.
//! Fire of Tzeentch — Whenever you cast an instant or sorcery spell, this creature deals 1 damage
//! to each opponent.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExaltedFlamerOfTzeentch
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            )),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Sorcerous Inspiration"),
        FlavorWord::new(1, "Fire of Tzeentch"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLAMER: &str = Card::ExaltedFlamerOfTzeentch;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exalted Flamer returns an instant at upkeep and burns when it is cast")
                .battlefield(P0, &[FLAMER, Card::Plains])
                .graveyard(P0, &[Prop::Sorcery])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Prop::Vanilla, Prop::Vanilla])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.has(Zone::Hand, Prop::Sorcery, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(Prop::Sorcery),
                    Resolve,
                    THEM.life(19),
                ]),
        ];
}
