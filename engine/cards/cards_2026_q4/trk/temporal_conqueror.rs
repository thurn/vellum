// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Conqueror {2}{G}
//! Creature — Na'kuhl Warrior, 2/3
//!
//! When this creature enters, mill three cards. Then return a land card from your graveyard to your
//! hand. If you can't, create a Treasure token. (To mill three cards, put the top three cards of
//! your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static MILL_THEN_RETURN_LAND: Effect = sequence(&[
    mill(you(), 3),
    choose(
        you(),
        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &create_tokens(you(), &TREASURE, 1),
    ),
]);

pub static CARD: CardDef = Printed::TemporalConqueror
    .abilities(&[when_enters(&MILL_THEN_RETURN_LAND)])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A land in the graveyard must be returned and makes no Treasure")
                .hand(P0, &[Card::TemporalConqueror])
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .graveyard(P0, &[Card::Mountain])
                .library(P0, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::TemporalConqueror),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Hand, Card::Mountain, 1),
                    ME.controls(Token::TreasureToken.name, 0),
                ]),
        ];
}
