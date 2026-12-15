// Generated from the card store by `just card header`: notes go below the end marker.
//! Courser of Kruphix {1}{G}{G}
//! Enchantment Creature — Centaur, 2/4
//!
//! Play with the top card of your library revealed.
//! You may play lands from the top of your library.
//! Landfall — Whenever a land you control enters, you gain 1 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourserOfKruphix
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURSER: &str = Card::CourserOfKruphix;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A land played from the top of the library uses the turn's land play")
            .battlefield(P0, &[COURSER])
            .hand(P0, &[Card::Plains])
            .library(P0, &[Card::Forest, Card::Forest, Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.plays(Card::Forest),
                Resolve,
                ME.controls(Card::Forest, 1),
                ME.life(21),
                ME.library_top(&[Card::Forest, Card::Island]),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        // Only passing and playing the Plains in hand are legal.
        Scenario::new("An opposing Courser of Kruphix gives no access to the top land")
            .battlefield(P1, &[COURSER])
            .hand(P0, &[Card::Plains])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.plays(Card::Plains),
                ME.library_top(&[Card::Forest]),
                THEM.life(20),
            ]),
        Scenario::new("Drawing two cards under Courser of Kruphix reveals each drawn card")
            .interaction(&[Card::NightsWhisper])
            .battlefield(P0, &[COURSER, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::NightsWhisper])
            .library(P0, &[Card::Forest, Card::Plains, Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::NightsWhisper),
                Resolve,
                ME.life(18),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.library_top(&[Card::Island]),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(19),
                ME.library_top(&[Card::Island]),
            ]),
    ];
}
