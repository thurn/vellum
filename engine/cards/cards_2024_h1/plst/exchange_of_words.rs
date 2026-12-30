// Generated from the card store by `just card header`: notes go below the end marker.
//! Exchange of Words {1}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, choose two target creatures. For as long as this enchantment
//! remains on the battlefield, exchange the text boxes of those creatures.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExchangeOfWords
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, creature()))
        .effect(&exchange_rules_text(
            target(),
            target(),
            Duration::WhileSource(SourceBound::REMAINS),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WORDS: &str = Card::ExchangeOfWords;
    const TIM: &str = Card::ProdigalSorcerer;

    /// Player 0 casts Exchange of Words, whose ability targets a creature of each player, one of
    /// which has an activated ability. Player 1 can return a permanent of player 0 to their hand.
    const fn exchanging(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[TIM])
            .hand(P0, &[WORDS])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .battlefield(P1, &[TIM, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature keeps its name, power and toughness, and has the other's ability until the
        // enchantment leaves.
        exchanging("Exchange of Words lasts until it leaves the battlefield").actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.pt(TIM, 1, 1),
            ME.can_activate(Prop::Vanilla, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(TIM, false),
            THEM.casts(Prop::Removal),
            THEM.targets(WORDS),
            Resolve,
            ME.has(Zone::Hand, WORDS, 1),
            THEM.can_activate(TIM, true),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(Prop::Vanilla, false),
        ]),
        // The enchantment is gone as its ability resolves, so neither text box ever changes.
        exchanging("Exchange of Words leaves before its ability resolves").actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(Prop::Vanilla),
            THEM.casts(Prop::Removal),
            THEM.targets(WORDS),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, WORDS, 1),
            ME.can_activate(Prop::Vanilla, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(TIM, true),
        ]),
        // With one target gone there is nothing to exchange, and the other keeps its text.
        exchanging("Exchange of Words does nothing with one target gone").actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(Prop::Vanilla),
            THEM.casts(Prop::Removal),
            THEM.targets(Prop::Vanilla),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(TIM, true),
        ]),
        // The creature that stays keeps the text it took from the one that left.
        exchanging("Exchange of Words goes on when one creature leaves").actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(Prop::Vanilla),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Prop::Removal),
            THEM.targets(Prop::Vanilla),
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            THEM.can_activate(TIM, false),
        ]),
    ];
}
