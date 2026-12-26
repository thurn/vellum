// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebondeath, Dracolich {2}{B}{B}
//! Legendary Creature — Zombie Dragon, 5/2
//!
//! Flash
//! Flying
//! Ebondeath enters tapped.
//! You may cast this card from your graveyard if a creature not named Ebondeath, Dracolich died
//! this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "A creature not named Ebondeath, Dracolich", by the name it last had on the battlefield: a
/// creature that had become a copy of Ebondeath does not count.
static ANOTHER_NAME: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Named(Card::EbondeathDracolich)),
]);

pub static CARD: CardDef = Printed::EbondeathDracolich
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&ANOTHER_NAME)),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EBONDEATH: &str = Card::EbondeathDracolich;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ebondeath can be cast from the graveyard once a creature died")
                .interaction(&[Card::Murder])
                .battlefield(P0, &[Card::Swamp; 7])
                .battlefield(P1, &[Card::GrizzlyBears])
                .graveyard(P0, &[EBONDEATH])
                .hand(P0, &[Card::Murder])
                .actions(&[
                    ME.casts(Card::Murder),
                    Resolve,
                    ME.casts(EBONDEATH),
                    Resolve,
                    ME.tapped(EBONDEATH, 1),
                    ME.has(Zone::Graveyard, EBONDEATH, 0),
                ]),
        ];
}
