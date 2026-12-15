// Generated from the card store by `just card header`: notes go below the end marker.
//! People of the Woods {G}{G}
//! Creature — Human, 1/*
//!
//! People of the Woods's toughness is equal to the number of Forests you control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeopleOfTheWoods
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOODS: &str = Card::PeopleOfTheWoods;
    const RHINO: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Four Forests make it 1/4, so it survives the 3 damage of a 3/3. Once one of them is
        // destroyed it is 1/3 with 3 damage marked, and state-based actions put it into its
        // owner's graveyard.
        Scenario::new("People of the Woods dies when a Forest is destroyed after combat damage")
            .interaction(&[Card::StripMine])
            .battlefield(P0, &[RHINO, Card::StripMine])
            .battlefield(
                P1,
                &[
                    WOODS,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                THEM.pt(WOODS, 1, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RHINO),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, WOODS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.controls(WOODS, 1),
                ME.activates(Card::StripMine, 1), // {T}, Sacrifice
                ME.targets(Card::Forest),
                Resolve,
                THEM.controls(Card::Forest, 3),
                THEM.has(Zone::Graveyard, WOODS, 1),
            ]),
        // With its last Forest destroyed it is 1/0 and dies.
        Scenario::new("People of the Woods with no Forests dies")
            .interaction(&[Card::StripMine])
            .battlefield(P0, &[WOODS, Card::Forest, Card::StripMine])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.pt(WOODS, 1, 1),
                ME.activates(Card::StripMine, 1), // {T}, Sacrifice
                ME.targets(Card::Forest),
                Resolve,
                ME.has(Zone::Graveyard, WOODS, 1),
            ]),
        // A characteristic-defining ability works in every zone (CR 604.3): in a hand it counts
        // the Forests its owner controls and not the opponent's. The Forest in the hand is a
        // land still to play, which keeps the game in the main phase.
        Scenario::new("People of the Woods in a hand counts its owner's Forests")
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[WOODS, Card::Forest])
            .actions(&[ME.pt_in(Zone::Hand, WOODS, 1, 2)]),
        Scenario::new("People of the Woods grows when a third Forest enters")
            .battlefield(P0, &[WOODS, Card::Forest, Card::Forest])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.pt(WOODS, 1, 2),
                ME.plays(Card::Forest),
                ME.pt(WOODS, 1, 3),
            ]),
    ];
}
