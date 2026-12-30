// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fourteenth Doctor {R/G}{W}{U}
//! Legendary Creature — Time Lord Doctor, 3/4
//!
//! When you cast this spell, reveal the top fourteen cards of your library. Put all Doctor cards
//! revealed this way into your graveyard and the rest on the bottom of your library in a random
//! order.
//! You may have The Fourteenth Doctor enter as a copy of a Doctor card in your graveyard that was
//! put there from your library this turn. If you do, it gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Doctor card in your graveyard that was put there from your library this turn"
const FROM_LIBRARY: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Doctor),
    Filter::Whose(&Players::You),
    Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Library),
    },
]);

pub static CARD: CardDef = Printed::TheFourteenthDoctor
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(14),
                take: Taken::ChooseRevealed(&Choose {
                    count: u8::MAX,
                    up_to: false,
                    filter: Filter::Subtype(Subtype::Doctor),
                    to: PutTo::Graveyard,
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Random),
            }),
        Ability::replacing(&Replacement::enter_as_copy_then_gain(
            &FROM_LIBRARY,
            Keywords::HASTE,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FOURTEENTH: &str = Card::TheFourteenthDoctor;
    const SECOND: &str = Card::TheSecondDoctor;
    const SEVENTH: &str = Card::TheSeventhDoctor;
    const LANDS: &[&str] = &[Card::Mountain, Card::Plains, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // The Second Doctor was in the graveyard already, so only The Seventh Doctor, a 3/6, is
        // offered. The copy attacks at once.
        Scenario::new(
            "The Fourteenth Doctor copies a Doctor put there from the library and has haste",
        )
        .interaction(&[SECOND, SEVENTH])
        .hand(P0, &[FOURTEENTH])
        .battlefield(P0, LANDS)
        .graveyard(P0, &[SECOND])
        .library(P0, &[Card::Island, SEVENTH, Card::Forest])
        .actions(&[
            ME.casts(FOURTEENTH),
            Resolve,
            ME.has(Zone::Graveyard, SEVENTH, 1),
            ME.has_cards(Zone::Library, 2),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.chooses(DecisionKind::ChooseUpTo, SEVENTH),
            stack(0),
            ME.controls(SEVENTH, 1),
            ME.pt(SEVENTH, 3, 6),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SEVENTH),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
        Scenario::new("The Fourteenth Doctor enters as itself if the copy is declined")
            .interaction(&[SEVENTH])
            .hand(P0, &[FOURTEENTH])
            .battlefield(P0, LANDS)
            .library(P0, &[SEVENTH])
            .actions(&[
                ME.casts(FOURTEENTH),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.controls(FOURTEENTH, 1),
                ME.has(Zone::Graveyard, SEVENTH, 1),
            ]),
    ];
}
