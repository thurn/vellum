// Generated from the card store by `just card header`: notes go below the end marker.
//! The Flux {2}{R}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
//! I — This Saga deals 4 damage to target creature an opponent controls.
//! II, III, IV, V — Exile the top card of your library. You may play that card this turn.
//! VI — Add six {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFlux
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::chapters::<2, 5>().effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::chapter(6).effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(6))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLUX: &str = Card::TheFlux;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the card a later chapter exiles may be played that turn")
                .at(1, P0, TurnStep::Upkeep)
                .permanents(P0, &[Permanent::new(FLUX).counters(CounterKind::Lore, 1)])
                .library(P0, &[Card::Mountain; 3])
                .actions(&[
                    advance_to(1, TurnStep::PrecombatMain),
                    Resolve,
                    ME.plays(Card::Mountain),
                    ME.controls(Card::Mountain, 1),
                ]),
        ];
}
