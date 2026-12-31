// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Emancipation {3}{R}{R}{R}
//! Enchantment
//!
//! If a source you control would deal damage to a permanent or player, it deals triple that damage
//! to that permanent or player instead.
// End of the generated card header.

use crate::prelude::*;

static TRIPLES: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::FieryEmancipation
    .abilities(&[Ability::replacing(&damage_times(&TRIPLES, 3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMANCIPATION: &str = Card::FieryEmancipation;
    const BOLT: &str = Card::LightningBolt;
    const MENDING: &str = Card::MendingHands;

    /// P0 has Fiery Emancipation and casts Mending Hands on themselves, then Lightning Bolt at
    /// themselves: 3 damage meets a tripling and a shield of 4. The Plains left in hand keeps
    /// P0's main phase a decision once the Bolt has resolved.
    const fn ordering(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT, MENDING])
            .battlefield(P0, &[EMANCIPATION, Card::Plains, Card::Mountain])
            .hand(P0, &[MENDING, BOLT, Card::Plains])
    }

    const MEND_THEN_BOLT: [Action; 6] = [
        ME.casts(MENDING),
        ME.targets_player(ME),
        Resolve,
        ME.casts(BOLT),
        ME.targets_player(ME),
        Resolve,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fiery Emancipation triples Lightning Bolt's damage to a player")
            .interaction(&[BOLT])
            .battlefield(P0, &[EMANCIPATION, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(11),
            ]),
        // Each applies once to the event (CR 614.5), and multipliers alone apply in any
        // order with no question: 3 times 3 times 3 is 27.
        Scenario::new("two Fiery Emancipations multiply Lightning Bolt's damage by 9")
            .interaction(&[BOLT])
            .life(P1, 30)
            .battlefield(P0, &[EMANCIPATION, EMANCIPATION, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(3),
            ]),
        // The opponent's Bolt is not a source P0 controls.
        Scenario::new("Fiery Emancipation does not triple an opponent's Lightning Bolt")
            .interaction(&[BOLT])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[EMANCIPATION])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
        // "If a creature with trample you control would deal combat damage to a blocking
        // creature while you control Fiery Emancipation, you must assign its unmodified
        // damage." The 2/1 attacker is unblocked and deals 6.
        Scenario::new("Fiery Emancipation triples a creature's combat damage")
            .battlefield(P0, &[EMANCIPATION, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
        // "If an effect asks you to divide damage among targets, you must divide the
        // unmodified damage before tripling it." Fire divides 2 damage into 1 to the 2/2 and 1
        // to P1, and each share is tripled to 3.
        Scenario::new("Fiery Emancipation triples divided damage from Fire")
            .interaction(&[Card::FireIce, Card::LordOfAtlantis])
            .battlefield(P0, &[EMANCIPATION, Card::Mountain, Card::Island])
            .battlefield(P1, &[Card::LordOfAtlantis])
            .hand(P0, &[Card::FireIce])
            .actions(&[
                ME.casts(Card::FireIce),
                ME.target_count(2),
                ME.targets(Card::LordOfAtlantis),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, Card::LordOfAtlantis, 1),
                THEM.life(17),
            ]),
        // The trampler assigns its unmodified damage: 1 to its 2/1 blocker and 5 to the
        // defending player, which is tripled to 15.
        Scenario::new("Fiery Emancipation triples trample damage after assignment")
            .interaction(&[Card::ColossalDreadmaw])
            .battlefield(P0, &[EMANCIPATION, Card::ColossalDreadmaw])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::ColossalDreadmaw),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(5),
            ]),
        // "The player or the controller of the permanent chooses the order in which they
        // apply." The shield first prevents all 3.
        ordering("preventing first, Mending Hands stops a Bolt under Fiery Emancipation").actions(
            &[
                MEND_THEN_BOLT[0],
                MEND_THEN_BOLT[1],
                MEND_THEN_BOLT[2],
                MEND_THEN_BOLT[3],
                MEND_THEN_BOLT[4],
                MEND_THEN_BOLT[5],
                ME.picks(MENDING),
                ME.life(20),
            ],
        ),
        // Tripling first makes 9, of which the shield prevents 4.
        ordering("tripling first, a Bolt under Fiery Emancipation gets 5 past Mending Hands")
            .actions(&[
                MEND_THEN_BOLT[0],
                MEND_THEN_BOLT[1],
                MEND_THEN_BOLT[2],
                MEND_THEN_BOLT[3],
                MEND_THEN_BOLT[4],
                MEND_THEN_BOLT[5],
                ME.picks(EMANCIPATION),
                ME.life(15),
            ]),
        Scenario::new("Fiery Emancipation triples Shock's damage")
            .interaction(&[Card::Shock])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::FieryEmancipation, Card::Mountain])
            .hand(P0, &[Card::Shock])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Shock),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
            ]),
    ];
}
