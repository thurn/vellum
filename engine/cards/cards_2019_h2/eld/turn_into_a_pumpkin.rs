// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn into a Pumpkin {3}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. Draw a card.
//! Adamant — If at least three blue mana was spent to cast this spell, create a Food token. (It's
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TurnIntoAPumpkin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(you(), 1),
            if_then(
                Condition::SpentMana(mana("{U}{U}{U}")),
                &create_tokens(you(), &FOOD, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It), (1, Reference::Name)])])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
