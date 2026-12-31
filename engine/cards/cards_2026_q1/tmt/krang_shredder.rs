// Generated from the card store by `just card header`: notes go below the end marker.
//! Krang & Shredder {4}{U/B}{U/B}
//! Legendary Creature — Utrom Human Ninja, 6/7
//!
//! Whenever Krang & Shredder enter or attack, each opponent exiles cards from the top of their
//! library until they exile a nonland card.
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, you may cast a card exiled with Krang & Shredder without paying its mana
//! cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Revealing and then exiling the whole run, lands included, links every card to the source.
const EXILE_UNTIL_NONLAND: Effect = for_each_player(
    Players::EachOpponent,
    &sequence(&[
        Effect::RevealUntil {
            player: Players::ThatPlayer,
            filter: Filter::Not(&Filter::Types(Types::LAND)),
            then: None,
        },
        exile_linked(those()),
    ]),
);

pub static CARD: CardDef = Printed::KrangShredder
    .abilities(&[
        when_enters(&EXILE_UNTIL_NONLAND),
        whenever_attacks(&EXILE_UNTIL_NONLAND).in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may_cast_on(you(), exiled_with_this(), &CastTerms::FREE)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Disappear")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KRANG: &str = Card::KrangShredder;
    const SPELL: &str = Card::Divination;

    const ATTACKS: Scenario = Scenario::new("")
        .interaction(&[Card::LightningBolt, SPELL])
        .battlefield(P0, &[KRANG, Prop::Vanilla, Card::Mountain])
        .hand(P0, &[Card::LightningBolt])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Forest, SPELL, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACKS
            .titled("Krang & Shredder cast an opponent's card but never their land")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KRANG),
                ME.done_attacking(),
                Resolve,
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Exile, SPELL, 1),
                THEM.has(Zone::Library, Card::Swamp, 1),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, SPELL),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                THEM.has(Zone::Graveyard, SPELL, 1),
                THEM.has(Zone::Exile, Card::Forest, 1),
            ]),
        Scenario::new("Krang & Shredder offer nothing when only lands were exiled")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[KRANG, Prop::Vanilla, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P1, &[Card::Forest, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KRANG),
                ME.done_attacking(),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.has_cards(Zone::Exile, 2),
            ]),
    ];
}
