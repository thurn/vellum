// Generated from the card store by `just card header`: notes go below the end marker.
//! Pick Up the Pace {1}{R}
//! Enchantment
//!
//! Whenever a creature you control that entered this turn attacks, exile the top card of your
//! library.
//! You may play cards exiled with this enchantment as long as you attacked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::EnteredThisTurn,
    ])),
);

static PLAY_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: true,
        pay_life: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::PickUpThePace
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&exile_linked(top_of_library(&you(), 1))),
        Ability::rule_change(&PLAY_EXILED).only_if(&Condition::AttackedThisTurn(Players::You)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACE: &str = Card::PickUpThePace;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Pick Up the Pace: attacking haste creature exiles top card to play")
        .interaction(&[Card::RagingGoblin, Card::LightningBolt])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                PACE,
            ],
        )
        .hand(P0, &[Card::RagingGoblin])
        .library(P0, &[Card::LightningBolt])
        .actions(&[
            ME.casts(Card::RagingGoblin),
            Resolve,
            ME.passes(),
            ME.attacks_with(Card::RagingGoblin),
            Resolve,
            ME.has(Zone::Exile, Card::LightningBolt, 1),
            ME.casts(Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ])];
}
