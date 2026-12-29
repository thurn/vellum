// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, Most Attitude {3}{R}
//! Legendary Creature — Mutant Ninja Turtle, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Alliance — Whenever another creature you control enters, you may exile the top card of your
//! library.
//! Whenever Raphael attacks, until end of turn, you may play a card exiled with Raphael.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// "You may play a card exiled with Raphael."
static PLAY_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayOneExiledWithThis,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::RaphaelMostAttitude
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&may(you(), &exile_linked(top_of_library(&you(), 1)))),
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::ChangeRule {
            rule: &PLAY_EXILED,
            duration: Duration::EndOfTurn,
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAPHAEL: &str = Card::RaphaelMostAttitude;
    const BEARS: &str = Prop::GreenCreature;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] = &[
        // Attacking lets you play only one card exiled with Raphael, not a second.
        Scenario::new("Raphael, Most Attitude lets you play one exiled card, not two")
            .permanents(
                P0,
                &[
                    Permanent::new(RAPHAEL).exiled_with(&[BEARS, LIONS]),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Plains),
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAPHAEL),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        // A card exiled by Alliance after Raphael attacked can still be played that turn (CR
        // 611.2c).
        Scenario::new("Raphael, Most Attitude permission reaches a card exiled later in the turn")
            .battlefield(P0, &[RAPHAEL, Card::Plains, Card::Forest, Card::Forest])
            .hand(P0, &[LIONS])
            .library(P0, &[BEARS, Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAPHAEL),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(LIONS),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, BEARS, 1),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        // Playing a land exiled with Raphael uses up the one-card permission.
        Scenario::new("Raphael, Most Attitude land play uses up the one-card permission")
            .permanents(
                P0,
                &[
                    Permanent::new(RAPHAEL).exiled_with(&[Card::Forest, LIONS]),
                    Permanent::new(Card::Plains),
                ],
            )
            .hand(P0, &[BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAPHAEL),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                // Only Pass and casting Grizzly Bears from hand are offered; Savannah Lions in
                // exile is no longer castable after playing Forest.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
