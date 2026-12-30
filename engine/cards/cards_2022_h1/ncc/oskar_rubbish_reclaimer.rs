// Generated from the card store by `just card header`: notes go below the end marker.
//! Oskar, Rubbish Reclaimer {3}{U}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! This spell costs {1} less to cast for each different mana value among cards in your graveyard.
//! Whenever you discard a nonland card, you may cast it from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

const MANA_VALUES: Amount = Amount::Distinct(Quality::ManaValue, &GRAVEYARD);

pub static CARD: CardDef = Printed::OskarRubbishReclaimer
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&MANA_VALUES)).on_the_stack(),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Discards, Subject::A(nonland())).whose(Players::You),
        )
        // A discarded card that went elsewhere, as one with madness does, is not in the
        // graveyard to cast from.
        .effect(&may_cast_on(
            you(),
            Objects::TriggeredOnIn(Zone::Graveyard),
            &CastTerms::PLAIN,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OSKAR: &str = Card::OskarRubbishReclaimer;
    const LOOTING: &str = Card::FaithlessLooting;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // Mana values 0, 1 and 2, the two cards of value 2 counted once: {3} off.
        Scenario::new("each different mana value in your graveyard takes off {1}")
            .interaction(&[BOLT, Card::LightningHelix])
            .hand(P0, &[OSKAR])
            .graveyard(
                P0,
                &[Card::Island, BOLT, Card::LightningHelix, Card::Counterspell],
            )
            .battlefield(P0, &[Card::Island, Card::Swamp])
            .actions(&[ME.casts(OSKAR), Resolve, ME.controls(OSKAR, 1)]),
        Scenario::new("a discarded Bolt is cast from the graveyard as Looting resolves")
            .interaction(&[LOOTING, BOLT])
            .hand(P0, &[LOOTING, BOLT, Card::Island])
            .battlefield(P0, &[OSKAR, Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(BOLT),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.tapped(Card::Mountain, 2),
            ]),
    ];
}
