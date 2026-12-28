// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitzball Stadium {X}{U}
//! Artifact
//!
//! When this artifact enters, support X. (Put a +1/+1 counter on each of up to X target creatures.)
//! Go for the Goal! — {3}, {T}: Until end of turn, target creature gains "Whenever this creature
//! deals combat damage to a player, draw a card for each kind of counter on it" and it can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It can't be blocked this turn."
static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(target()),
    when: When::AsUsual,
};

const DRAWS: Ability =
    Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::CounterKind, &Objects::This),
    });

pub static CARD: CardDef = Printed::BlitzballStadium
    .abilities(&[
        // Support on a permanent names other creatures (see CR 701.41a).
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()).other())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
                change_rule(&UNBLOCKABLE, Duration::EndOfTurn),
            ])),
    ])
    .grants(&[DRAWS])
    .flavor_words(&[FlavorWord::new(1, "Go for the Goal!")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STADIUM: &str = Card::BlitzballStadium;
    const GROWTH: &str = Card::Battlegrowth;
    const OILED: &[Permanent] = &[Permanent::new(Prop::Vanilla).counters(CounterKind::Oil, 1)];
    const LANDS: &[&str] = &[
        STADIUM,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // X is what the artifact was cast with, read by its enters ability.
        Scenario::new("Blitzball Stadium supports as many creatures as the X it was cast with")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[STADIUM])
            .actions(&[
                ME.casts(STADIUM),
                ME.x(2),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
        // Two counters of one kind and one of another are two cards.
        Scenario::new("Blitzball Stadium's goal draws for each kind of counter")
            .interaction(&[GROWTH])
            .permanents(P0, OILED)
            .battlefield(P0, LANDS)
            .hand(P0, &[GROWTH, GROWTH])
            .library(P0, &[Card::Swamp; 4])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.casts(GROWTH),
                Resolve,
                ME.activates(STADIUM, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Hand, Card::Swamp, 2),
            ]),
        // The creature is gone as its ability resolves, so the ability reads the counters it last
        // had (see CR 608.2h).
        Scenario::new("Blitzball Stadium's goal counts the kinds on a creature that has left")
            .interaction(&[Card::Murder, GROWTH])
            .permanents(P0, OILED)
            .battlefield(P0, LANDS)
            .hand(P0, &[GROWTH])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Murder])
            .library(P0, &[Card::Swamp; 4])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.activates(STADIUM, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                ME.passes(),
                THEM.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Swamp, 2),
            ]),
    ];
}
