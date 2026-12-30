// Generated from the card store by `just card header`: notes go below the end marker.
//! Fastbond {G}
//! Enchantment
//!
//! You may play any number of lands on each of your turns.
//! Whenever you play a land, if it wasn't the first land you played this turn, this enchantment
//! deals 1 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Fastbond
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(u8::MAX),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &Trigger::of(TriggerEvent::PlaysLand, Subject::A(Filter::Any)).whose(Players::You),
        )
        .only_if(&Condition::Compare(
            Amount::LandsPlayedThisTurn(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&deal_damage_to(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FASTBOND: &str = Card::Fastbond;

    pub const SCENARIOS: &[Scenario] = &[
        // The Forest played before Fastbond arrived was the first land of the turn, so each
        // later one deals damage.
        Scenario::new("Fastbond deals damage for each land played after the first")
            .hand(P0, &[FASTBOND, Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.plays(Card::Forest),
                ME.casts(FASTBOND),
                Resolve,
                ME.plays(Card::Forest),
                Resolve,
                ME.life(19),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(18),
            ]),
        // The first land of the turn deals nothing.
        Scenario::new("Fastbond deals no damage for the first land of the turn")
            .battlefield(P0, &[FASTBOND])
            .hand(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.plays(Card::Forest),
                ME.life(20),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(19),
            ]),
    ];
}
