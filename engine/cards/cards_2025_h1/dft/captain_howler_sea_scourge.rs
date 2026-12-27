// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Howler, Sea Scourge {2}{U}{R}
//! Legendary Creature — Shark Pirate, 5/4
//!
//! Ward—{2}, Pay 2 life.
//! Whenever you discard one or more cards, target creature gets +2/+0 until end of turn for each
//! card discarded this way. Whenever that creature deals combat damage to a player this turn, you
//! draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "+2 for each card discarded this way."
const TWO_PER_CARD: Amount = Amount::Times(2, &Amount::Carried);

pub static CARD: CardDef = Printed::CaptainHowlerSeaScourge
    .abilities(&[
        Ability::ward(Cost::of(mana("{2}"), &[CostPart::Life(2)])),
        Ability::triggered(&Trigger::discards(Players::You).batched())
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(&TWO_PER_CARD, &Amount::Fixed(0))],
                    Duration::EndOfTurn,
                ),
                delay_with(2, target()),
            ])),
        // "That creature" is the one the discard ability targeted.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOWLER: &str = Card::CaptainHowlerSeaScourge;
    const BEAR: &str = Prop::GreenCreature;

    /// Two cards discarded together trigger it once for +4/+0, and the creature it targeted
    /// draws a card for the combat damage.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("discarding two cards at once gives +4/+0 and a card for combat damage")
            .interaction(&[Card::FaithlessLooting])
            .battlefield(P0, &[HOWLER, BEAR, Card::Mountain])
            .hand(P0, &[Card::FaithlessLooting, Card::Island, Card::Swamp])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Forest, Card::Plains],
            )
            .actions(&[
                ME.casts(Card::FaithlessLooting),
                Resolve,
                ME.picks(Card::Island),
                ME.picks(Card::Swamp),
                ME.targets(BEAR),
                stack(1),
                Resolve,
                ME.pt(BEAR, 6, 2),
                ME.has_cards(Zone::Hand, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
                ME.has_cards(Zone::Hand, 3),
            ]),
        // "This turn": the opponent's creature draws nothing when it deals combat damage
        // on their turn.
        Scenario::new("Captain Howler stops watching the creature at the end of the turn")
            .interaction(&[Card::FaithlessLooting, Card::HillGiant])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[HOWLER, Card::Mountain])
            .battlefield(P1, &[Card::HillGiant])
            .hand(P0, &[Card::FaithlessLooting, Card::Island, Card::Swamp])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Forest, Card::Plains],
            )
            .actions(&[
                ME.casts(Card::FaithlessLooting),
                Resolve,
                ME.picks(Card::Island),
                ME.picks(Card::Swamp),
                ME.targets(Card::HillGiant),
                stack(1),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
