// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Sun's Twilight {X}{G}
//! Sorcery
//!
//! Reveal the top X plus one cards of your library. Choose a creature card and/or a land card from
//! among them. Put those cards into your hand and the rest on the bottom of your library in a
//! random order. If X is 5 or more, instead put the chosen cards onto the battlefield or into your
//! hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card and/or a land card."
const KINDS: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::LAND),
]);

/// "Reveal the top X plus one cards of your library. Choose ... Put those cards [to] and the
/// rest on the bottom of your library in a random order."
const fn twilight(to: PutTo) -> Effect {
    Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Plus(1, &Amount::X),
        take: Taken::OneOfEach(&KINDS, to),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    }
}

pub static CARD: CardDef = Printed::GreenSunsTwilight
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
        &twilight(PutTo::BattlefieldOrHand {
            tapped: false,
            only: Types::NONE,
            your_turn: false,
        }),
        &twilight(PutTo::Hand { reveal: false }),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
