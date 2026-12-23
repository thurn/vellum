// Generated from the card store by `just card header`: notes go below the end marker.
//! Weftwalking {4}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, if you cast it, shuffle your hand and graveyard into your library,
//! then draw seven cards.
//! The first spell each player casts during each of their turns may be cast without paying its mana
//! cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Weftwalking
    .abilities(&[
        when_enters(&sequence(&[
            shuffle_into(
                you(),
                Objects::CardsIn {
                    players: &you(),
                    zones: &[Zone::Hand, Zone::Graveyard],
                },
            ),
            draw(you(), 7),
        ]))
        .only_if(&Condition::Cast(Objects::This)),
        Ability::rule_change(&RuleChange::nth_spell_without_paying(
            1,
            Players::EachPlayer,
            Filter::Any,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WEFTWALKING: &str = Card::Weftwalking;
    const THEIRS: &[&str] = &[
        Card::Plains,
        Card::Island,
        Card::Swamp,
        Card::Mountain,
        Card::Forest,
        Card::Plains,
        Card::Island,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // It triggers once, on its own arrival, and changes only its controller's cards.
        Scenario::new("Weftwalking's caster shuffles away a hand and graveyard for seven cards")
            .battlefield(P0, &[Card::Island; 6])
            .hand(P0, &[WEFTWALKING, Card::Swamp])
            .graveyard(P0, &[Card::Swamp])
            .library(P0, &[Prop::ColorlessCreature; 30])
            .hand(P1, &[Card::Forest])
            .graveyard(P1, &[Card::Forest])
            .library(P1, THEIRS)
            .actions(&[
                ME.casts(WEFTWALKING),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 7),
                ME.has_cards(Zone::Graveyard, 0),
                THEM.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                // The opponent doesn't shuffle.
                THEM.library_top(THEIRS),
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 6),
            ]),
        // The first spell is free from whatever zone it may be cast from.
        Scenario::new("Weftwalking frees a spell cast from the graveyard")
            .interaction(&[Card::LurrusOfTheDreamDen])
            .battlefield(P0, &[WEFTWALKING, Card::LurrusOfTheDreamDen])
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Prop::GreenCreature,
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
