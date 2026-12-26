// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Visionary {1}{R}
//! Creature — Human Wizard, 3/1
//!
//! {T}: This creature deals 2 damage to you. Exile the top card of your library. You may play that
//! card this turn. Activate only as a sorcery.
//! When you play a card exiled with this creature, transform this creature.
//!
//! Volt-Charged Berserker
//! Creature — Human Berserker, 4/3
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VoltaicVisionary,
    PrintedShape::VoltaicVisionary,
    &[
        Printed::VoltaicVisionary.abilities(&[
            Ability::activated(Cost::TAP)
                .effect(&sequence(&[
                    deal_damage_to(Players::You, 2),
                    exile_linked(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ]))
                .as_a_sorcery(),
            Ability::triggered(
                &Trigger::of(
                    TriggerEvent::PlaysExiledWithThis,
                    vellum_card::Subject::A(Filter::Any),
                )
                    .whose(Players::You),
            )
            .effect(&transform(Objects::This)),
        ]),
        Printed::VoltChargedBerserker.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
