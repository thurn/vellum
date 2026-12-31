// Generated from the card store by `just card header`: notes go below the end marker.
//! Daredevil, Fearless Fighter {2}{R}
//! Legendary Creature — Human Hero, 3/3
//!
//! Whenever a source you control deals damage to you, Daredevil deals that much damage to target
//! opponent.
//! Whenever Daredevil attacks, exile the top card of your library. Daredevil deals damage to you
//! equal to that card's mana value. You may play it this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DaredevilFearlessFighter
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Whose(&Players::You)),
            Players::You,
            false,
        ))
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Carried,
        }),
        whenever_attacks(&sequence(&[
            exile(top_of_library(&you(), 1)),
            Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::ManaValue(those()),
            },
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAREDEVIL: &str = Card::DaredevilFearlessFighter;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("damage you deal to yourself is dealt to the opponent too")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[DAREDEVIL, "Mountain"])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                Resolve,
                ME.life(17),
                THEM.life(17),
            ]),
        Scenario::setup()
            .titled("the card it exiles as it attacks can be cast after its damage")
            .battlefield(P0, &[DAREDEVIL, "Forest", "Forest"])
            .library(P0, &[BEARS])
            .library(P1, &["Mountain"])
            .actions(&[
                ME.attacks_with(DAREDEVIL),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(18),
                THEM.life(15),
                THEM.has(Zone::Exile, "Mountain", 0),
                ME.casts(BEARS),
                Resolve,
                ME.has(Zone::Battlefield, BEARS, 1),
            ]),
    ];
}
