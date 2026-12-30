// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacious Reshapers {2}{R}
//! Creature — Human Artificer, 3/3
//!
//! {T}, Sacrifice an artifact: Reveal cards from the top of your library until you reveal an
//! artifact card. Put that card onto the battlefield and the rest on the bottom of your library in
//! a random order. This creature deals damage to you equal to the number of cards revealed this
//! way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AudaciousReshapers
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&sequence(&[
        reveal_until_then(
            you(),
            Filter::Types(Types::ARTIFACT),
            &Revealed::new(
                PutTo::Battlefield { tapped: false },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
        // "The number of cards revealed this way" counts the artifact too.
        Effect::DealDamage {
            to: Recipients::Players(Players::You),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
