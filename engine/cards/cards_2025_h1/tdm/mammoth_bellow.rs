// Generated from the card store by `just card header`: notes go below the end marker.
//! Mammoth Bellow {2}{G}{U}{R}
//! Sorcery
//!
//! Create a 5/5 green Elephant creature token.
//! Harmonize {5}{G}{U}{R} (You may cast this card from your graveyard for its harmonize cost. You
//! may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this
//! spell.)
// End of the generated card header.

use crate::prelude::*;

static ELEPHANT: CardDef = Token::ElephantTokenG55.card();

pub static CARD: CardDef = Printed::MammothBellow
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEPHANT, 1))])
    .casting(&[CastingOption::harmonize(mana("{5}{G}{U}{R}"))])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BELLOW: &str = Card::MammothBellow;
    const ELEPHANT: &str = super::ELEPHANT.name;
    /// A white 3/1 flier: power 3 reduces the harmonize cost by {3}.
    const THREE: &str = Prop::Flier;
    const HARMONIZE: Action = Action::Cast {
        player: P0,
        card: BELLOW,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const LANDS: [&str; 5] = [
        Card::Forest,
        Card::Island,
        Card::Mountain,
        Card::Forest,
        Card::Forest,
    ];
    /// A blue 2/1: power 2 reduces the cost by {2}, too little for six lands.
    const TWO: &str = Prop::Vanilla;
    /// Six lands, a 3-power and a 2-power creature: only tapping the 3-power one makes the
    /// harmonize cost payable, and one land is left over.
    const WITH_CREATURES: [&str; 8] = [
        Card::Forest,
        Card::Island,
        Card::Mountain,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        THREE,
        TWO,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("cast from the hand, it creates a 5/5 green Elephant")
            .battlefield(P0, &LANDS)
            .hand(P0, &[BELLOW])
            .actions(&[
                ME.casts(BELLOW),
                Resolve,
                ME.controls(ELEPHANT, 1),
                ME.has(Zone::Graveyard, BELLOW, 1),
            ]),
        // Tapping the 3-power creature reduces {5}{G}{U}{R} to {2}{G}{U}{R}, which five of the
        // six lands pay. The spell is exiled as it resolves.
        Scenario::new("harmonize tapping a 3-power creature costs {2}{G}{U}{R}, then is exiled")
            .battlefield(P0, &WITH_CREATURES)
            .graveyard(P0, &[BELLOW])
            .actions(&[
                HARMONIZE,
                ME.picks_up_to(THREE),
                Resolve,
                ME.controls(ELEPHANT, 1),
                ME.tapped(THREE, 1),
                ME.tapped(TWO, 0),
                ME.tapped(Card::Forest, 3),
                ME.has(Zone::Exile, BELLOW, 1),
                ME.has(Zone::Graveyard, BELLOW, 0),
            ]),
        // With no creature tapped, eight lands pay the whole cost.
        Scenario::new("harmonize tapping nothing pays the full cost")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .graveyard(P0, &[BELLOW])
            .actions(&[
                HARMONIZE,
                Resolve,
                ME.controls(ELEPHANT, 1),
                ME.has(Zone::Exile, BELLOW, 1),
            ]),
        // A spell cast using harmonize is exiled whether it resolves or is countered.
        Scenario::new("harmonize countered, it is still exiled")
            .battlefield(P0, &WITH_CREATURES)
            .graveyard(P0, &[BELLOW])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                HARMONIZE,
                ME.picks_up_to(THREE),
                THEM.casts(Card::Counterspell),
                ME.controls(ELEPHANT, 0),
                ME.has(Zone::Exile, BELLOW, 1),
                ME.has(Zone::Graveyard, BELLOW, 0),
            ]),
    ];
}
