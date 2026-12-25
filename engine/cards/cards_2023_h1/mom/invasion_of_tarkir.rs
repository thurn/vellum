// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Tarkir {1}{R}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, reveal any number of Dragon cards from your hand. When you do, this
//! Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this
//! way. (X can be 0.)
//!
//! Defiant Thundermaw
//! Creature — Dragon, 4/4
//!
//! Flying, trample
//! Whenever a Dragon you control attacks, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const DRAGON_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfTarkir,
    PrintedShape::InvasionOfTarkir,
    &[
        Printed::InvasionOfTarkir.abilities(&[
            Ability::siege(),
            when_enters(&sequence(&[
                choose_any_number(
                    you(),
                    cards_in(Zone::Hand, &Players::You, Filter::Subtype(Subtype::Dragon)),
                    Prompt::new(Purpose::Choose),
                ),
                reveal(those()),
                Effect::Reflexive {
                    condition: None,
                    ability: AbilityIx::new(2),
                    carrying: Some(&Amount::Plus(2, &Amount::ThatMany)),
                    object: None,
                },
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::any_target().other())
                .effect(&Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Carried,
                }),
        ]),
        Printed::DefiantThundermaw
            .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
            .abilities(&[Ability::triggered(&DRAGON_ATTACKS)
                .target(&TargetSpec::any_target())
                .effect(&damage_from(
                    Objects::TriggeredOn,
                    &Recipients::target(SpecIx::new(0)),
                    Amount::Fixed(2),
                ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::InvasionOfTarkir;
    const DRAGON: &str = Card::ShivanDragon;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it deals 2 damage plus 1 for each Dragon card revealed")
                .interaction(&[DRAGON])
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .hand(P0, &[SIEGE, DRAGON, DRAGON])
                .actions(&[
                    ME.casts(SIEGE),
                    Resolve,
                    Resolve,
                    ME.picks_up_to(DRAGON),
                    ME.picks_up_to(DRAGON),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(16),
                    ME.has(Zone::Hand, DRAGON, 2),
                ]),
        ];
}
