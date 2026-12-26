// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Giant {2}{R}{R}
//! Creature — Elemental Giant, 3/4
//!
//! Whenever this creature attacks or becomes the target of a spell an opponent controls, choose one
//! —
//! • This creature deals 3 damage to each opponent.
//! • Exile the top two cards of your library. Choose one of them. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: [Mode; 2] = [
    Mode::new(
        &Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(3),
        },
        &[],
    ),
    Mode::new(
        &sequence(&[
            exile(top_of_library(&you(), 2)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]),
        &[],
    ),
];

const OPPONENTS_SPELL: Trigger = Trigger::BECOMES_TARGET_OF_SPELL.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::TectonicGiant
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&OPPONENTS_SPELL) })
            .choosing(&Modal::choose_one(&MODES)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tectonic Giant triggers when an opponent's spell targets it")
                .battlefield(P0, &[Card::TectonicGiant])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .interaction(&[Card::LightningBolt])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::TectonicGiant),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
