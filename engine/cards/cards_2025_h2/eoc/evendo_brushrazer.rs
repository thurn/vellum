// Generated from the card store by `just card header`: notes go below the end marker.
//! Evendo Brushrazer {2}{R}
//! Creature — Insect Warrior, 2/2
//!
//! Whenever you sacrifice a nontoken permanent, exile the top card of your library.
//! During your turn, as long as you've sacrificed a nontoken permanent this turn, you may play
//! cards exiled with this creature.
//! {T}, Sacrifice a land: Add {R}{R}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN: Filter = Filter::Not(&Filter::Token);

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

pub static CARD: CardDef = Printed::EvendoBrushrazer
    .abilities(&[
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(NONTOKEN)) },
        )
        .effect(&exile_linked(top_of_library(&you(), 1))),
        Ability::rule_change(&PLAY_EXILED).only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::SacrificedMatching(&NONTOKEN),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ]),
            ManaSet::of(ManaColor::Red, 2),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
