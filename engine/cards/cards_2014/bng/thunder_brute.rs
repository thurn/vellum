// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Brute {4}{R}{R}
//! Creature — Cyclops, 5/5
//!
//! Trample
//! Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, it gains haste until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderBrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::tribute(3),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&modify(
                Objects::This,
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::PermanentState;

    const BRUTE: &str = Card::ThunderBrute;
    const MOUNTAINS: &[&str] = &[Card::Mountain; 6];

    /// Thunder Brute on player 0's battlefield as a 5/5 with these keywords.
    const fn brute_with(keywords: Keywords) -> Action {
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(BRUTE),
                index: 0,
            },
            state: PermanentState {
                colors: Colors::RED,
                types: Types::CREATURE,
                subtypes: Subtypes::of(&[Subtype::Cyclops]),
                all_creature_types: false,
                keywords,
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((5, 5)),
            },
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thunder Brute's tribute paid: an 8/8 without haste")
            .hand(P0, &[BRUTE])
            .battlefield(P0, MOUNTAINS)
            .actions(&[
                ME.casts(BRUTE),
                Resolve,
                THEM.yes(),
                ME.counters(BRUTE, CounterKind::PlusOne, 3),
                ME.pt(BRUTE, 8, 8),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("Thunder Brute's tribute declined: a 5/5 that attacks that turn")
            .hand(P0, &[BRUTE])
            .battlefield(P0, MOUNTAINS)
            .actions(&[
                ME.casts(BRUTE),
                Resolve,
                THEM.no(),
                ME.counters(BRUTE, CounterKind::PlusOne, 0),
                stack(1),
                Resolve,
                brute_with(Keywords::TRAMPLE.union(Keywords::HASTE)),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRUTE),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                // The haste lasts until end of turn only.
                advance_to(2, TurnStep::Upkeep),
                brute_with(Keywords::TRAMPLE),
            ]),
        // Its ruling: the triggered ability resolves even if the creature has left the
        // battlefield. The opponent returns it to its owner's hand in response.
        Scenario::new("Thunder Brute's trigger resolves after it left the battlefield")
            .hand(P0, &[BRUTE])
            .battlefield(P0, MOUNTAINS)
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(BRUTE),
                Resolve,
                THEM.no(),
                stack(1),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, BRUTE, 1),
                advance_to(2, TurnStep::Upkeep),
                stack(0),
                ME.has(Zone::Hand, BRUTE, 1),
            ]),
    ];
}
