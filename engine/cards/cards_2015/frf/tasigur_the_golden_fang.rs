// Generated from the card store by `just card header`: notes go below the end marker.
//! Tasigur, the Golden Fang {5}{B}
//! Legendary Creature — Human Shaman, 4/5
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! {2}{G/U}{G/U}: Mill two cards, then return a nonland card of an opponent's choice from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TasigurTheGoldenFang
    .keywords(Keywords::DELVE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G/U}{G/U}"))).effect(&sequence(&[
            mill(you(), 2),
            choose_value(you(), ChosenKind::Opponent),
            choose(
                Players::Chosen,
                cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TASIGUR: &str = Card::TasigurTheGoldenFang;

    pub const SCENARIOS: &[Scenario] = &[
        // The controller chooses which opponent, and that player chooses any nonland card,
        // here one that was in the graveyard before the two were milled.
        Scenario::new("The chosen third player returns a card to Tasigur's controller")
            .seats(3)
            .battlefield(
                P0,
                &[
                    TASIGUR,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .graveyard(P0, &[Prop::Vanilla, Card::Swamp])
            .library(P0, &[Prop::Instant; 3])
            .library(P1, &[Card::Island])
            .library(P2, &[Card::Island])
            .actions(&[
                ME.activates(TASIGUR, 0),
                Resolve,
                ME.chooses_player(Player(P2)),
                Player(P2).picks(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 2),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
            ]),
    ];
}
