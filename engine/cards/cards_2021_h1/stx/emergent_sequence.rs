// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergent Sequence {1}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! That land becomes a 0/0 green and blue Fractal creature that's still a land. Put a +1/+1 counter
//! on it for each land you had enter the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergentSequence
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        modify(
            those(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Fractal),
                Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
            ],
            Duration::Indefinite,
        ),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
        },
    ]))])
    .card();
