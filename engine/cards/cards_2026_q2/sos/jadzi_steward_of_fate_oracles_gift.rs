// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadzi, Steward of Fate {2}{U}
//! Legendary Creature — Human Wizard, 2/4
//!
//! Jadzi enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! When Jadzi enters, draw two cards, then discard two cards.
//!
//! Oracle's Gift {X}{X}{U}
//! Sorcery
//!
//! Create X 0/0 green and blue Fractal creature tokens, then put X +1/+1 counters on each Fractal
//! you control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::JadziStewardOfFateOraclesGift,
    PrintedShape::JadziStewardOfFate,
    &[
        Printed::JadziStewardOfFate.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            when_enters(&sequence(&[draw(you(), 2), discard(you(), 2)])),
        ]),
        Printed::OraclesGift
            .abilities(&[Ability::spell().effect(&sequence(&[
                create_tokens_arriving(you(), &FRACTAL, Amount::X, Arrival::NONE),
                Effect::AddCounters {
                    objects: permanents(Filter::All(&[Filter::Subtype(Subtype::Fractal), yours()])),
                    kind: CounterKind::PlusOne,
                    count: Amount::X,
                },
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
)
.creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Oracle's Gift counts an existing Fractal")
        .interaction(&[Card::Biomathematician])
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .hand(
            P0,
            &[Card::Biomathematician, Card::JadziStewardOfFateOraclesGift],
        )
        .library(P0, &[Card::Island; 3])
        .actions(&[
            ME.casts(Card::Biomathematician),
            Resolve,
            Resolve,
            ME.casts("Jadzi, Steward of Fate"),
            Resolve,
            Resolve,
            ME.picks(Card::Island),
            ME.picks(Card::Island),
            ME.casts_face("Oracle's Gift", FaceIx::BACK),
            ME.x(1),
            Resolve,
            ME.controls("Fractal Token", 2),
        ])];
}
