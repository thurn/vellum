// Generated from the card store by `just card header`: notes go below the end marker.
//! Civilized Scholar {2}{U}
//! Creature — Human Advisor, 0/1
//!
//! {T}: Draw a card, then discard a card. If a creature card is discarded this way, untap this
//! creature, then transform it.
//!
//! Homicidal Brute
//! Creature — Human Mutant, 5/1
//!
//! At the beginning of your end step, if this creature didn't attack this turn, tap this creature,
//! then transform it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CivilizedScholar,
    PrintedShape::CivilizedScholar,
    &[
        Printed::CivilizedScholar.abilities(&[Ability::activated(Cost::of(
            mana(""),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            if_then(
                Condition::Is(Objects::Discarded, creature()),
                &sequence(&[Effect::Untap(this()), transform(this())]),
            ),
        ]))]),
        Printed::HomicidalBrute.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .only_if(&Condition::Not(&Condition::Is(
            this(),
            Filter::AttackedThisTurn,
        )))
        .effect(&sequence(&[Effect::Tap(this()), transform(this())]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
