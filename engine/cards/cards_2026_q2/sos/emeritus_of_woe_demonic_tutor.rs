// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeritus of Woe {3}{B}
//! Creature — Vampire Warlock, 5/4
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! At the beginning of your end step, if two or more creatures died this turn, this creature
//! becomes prepared.
//!
//! Demonic Tutor {1}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EmeritusOfWoeDemonicTutor,
    PrintedShape::EmeritusOfWoe,
    &[
        Printed::EmeritusOfWoe.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&PREPARE),
        ]),
        Printed::DemonicTutor.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::Any,
            Found::ToHand,
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Emeritus of Woe is prepared after two deaths")
                .interaction(&[Card::Shock])
                .battlefield(
                    P0,
                    &[
                        Card::EmeritusOfWoeDemonicTutor,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Card::GrizzlyBears; 2])
                .hand(P0, &[Card::Shock; 2])
                .actions(&[
                    ME.casts(Card::Shock),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    ME.casts(Card::Shock),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Exile, "Demonic Tutor", 1),
                ]),
        ];
}
