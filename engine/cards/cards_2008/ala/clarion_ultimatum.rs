// Generated from the card store by `just card header`: notes go below the end marker.
//! Clarion Ultimatum {G}{G}{W}{W}{W}{U}{U}
//! Sorcery
//!
//! Choose five permanents you control. For each of those permanents, you may search your library
//! for a card with the same name as that permanent. Put those cards onto the battlefield tapped,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClarionUltimatum
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_cards_among(you(), permanents(yours()), 5),
        for_each_object(
            those(),
            &may(
                you(),
                &search(
                    you(),
                    Filter::SameNameAs(&Objects::Each),
                    Found::KeepWithoutShuffle,
                ),
            ),
        ),
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(those())
        }),
        shuffle(you()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ULTIMATUM: &str = Card::ClarionUltimatum;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "finds copies of chosen permanents and puts them onto the battlefield tapped",
    )
    .hand(P0, &[ULTIMATUM])
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Island,
            Card::Island,
        ],
    )
    .library(P0, &[Card::Forest, Card::Forest, Card::Swamp])
    .actions(&[
        ME.casts(ULTIMATUM),
        Resolve,
        ME.picks(Card::Forest),
        ME.picks(Card::Forest),
        ME.picks(Card::Forest),
        ME.picks(Card::Forest),
        ME.picks(Card::Forest),
        ME.yes(),
        ME.picks_up_to(Card::Forest),
        ME.yes(),
        ME.picks_up_to(Card::Forest),
        ME.no(),
        ME.no(),
        ME.no(),
        ME.controls(Card::Forest, 7),
        ME.has_cards(Zone::Library, 1),
    ])];
}
