// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelting Vat {4}
//! Artifact
//!
//! {1}, {T}, Sacrifice another artifact: Reveal the top eight cards of your library. Put up to two
//! noncreature artifact cards with total mana value less than or equal to the sacrificed artifact's
//! mana value from among them onto the battlefield and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_ARTIFACT: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::SmeltingVat
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .effect(&Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(8),
        take: Taken::ChooseRevealedTotal {
            choice: &Choose {
                count: 2,
                up_to: true,
                filter: NONCREATURE_ARTIFACT,
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            budget: &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
