// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Cruelty {6}{B}{B}
//! Creature — Archon, 6/6
//!
//! Flying
//! Whenever this creature enters or attacks, target opponent sacrifices a creature or planeswalker
//! of their choice, discards a card, and loses 3 life. You draw a card and gain 3 life.
// End of the generated card header.

use crate::prelude::*;

static EFFECT: Effect = sequence(&[
    sacrifice_chosen(
        target_player(),
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        1,
    ),
    discard(target_player(), 1),
    lose_life(target_player(), 3),
    draw(you(), 1),
    gain_life(you(), 3),
]);

pub static CARD: CardDef = Printed::ArchonOfCruelty
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&EFFECT).target(&TargetSpec::opponent()),
        whenever_attacks(&EFFECT)
            .target(&TargetSpec::opponent())
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHON: &str = Card::ArchonOfCruelty;

    const fn entering(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Swamp; 8])
            .hand(P0, &[ARCHON])
            .library(P0, &[Card::Swamp, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        entering("Archon's enters trigger makes the opponent choose a sacrifice before discarding")
            .battlefield(P1, &[Prop::Flier, Prop::Planeswalker])
            .hand(P1, &[Card::Forest, Card::Island])
            .actions(&[
                ME.casts(ARCHON),
                Resolve,
                Resolve,
                THEM.picks(Prop::Planeswalker),
                THEM.has(Zone::Graveyard, Prop::Planeswalker, 1),
                THEM.has_cards(Zone::Hand, 2),
                THEM.life(20),
                THEM.picks(Card::Forest),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.life(23),
            ]),
        Scenario::new("Archon's attack trigger goes on the stack before blockers")
            .interaction(&[Card::TormodsCrypt])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ARCHON])
            .graveyard(P0, &[Card::Swamp])
            .battlefield(P1, &[Prop::Flier, Card::TormodsCrypt])
            .actions(&[THEM.passes(), ME.attacks_with(ARCHON), stack(1)]),
        Scenario::new("Archon's attack trigger removes a flying blocker before it can block")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ARCHON])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .hand(P1, &[Card::Forest])
            .actions(&[
                ME.attacks_with(ARCHON),
                Resolve,
                THEM.picks(Prop::Flier),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(11),
                ME.life(23),
            ]),
        entering(
            "Archon's trigger still drains and draws when the opponent has nothing to give up",
        )
        .battlefield(P1, &[Card::Forest])
        .actions(&[
            ME.casts(ARCHON),
            Resolve,
            Resolve,
            THEM.controls(Card::Forest, 1),
            THEM.life(17),
            ME.has(Zone::Hand, Card::Swamp, 1),
            ME.life(23),
        ]),
        entering(
            "Archon wins before the opponent can put Blood Artist's death trigger on the stack",
        )
        .interaction(&[Card::BloodArtist])
        .battlefield(P1, &[Card::BloodArtist])
        .life(P1, 3)
        .actions(&[ME.casts(ARCHON), Resolve, Resolve, wins(ME)]),
    ];
}
