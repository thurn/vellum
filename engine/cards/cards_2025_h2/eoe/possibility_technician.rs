// Generated from the card store by `just card header`: notes go below the end marker.
//! Possibility Technician {2}{R}
//! Creature — Kavu Artificer, 3/3
//!
//! Whenever this creature or another Kavu you control enters, exile the top card of your library.
//! For as long as that card remains exiled, you may play it if you control a Kavu.
//! Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KAVU: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Kavu),
    Filter::Whose(&Players::You),
]);

const THIS_OR_ANOTHER_KAVU: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(KAVU),
);

const YOU_CONTROL_A_KAVU: Condition = Condition::Compare(
    Amount::Count(&permanents(KAVU)),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::PossibilityTechnician
    .abilities(&[
        Ability::triggered(&THIS_OR_ANOTHER_KAVU).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().only_if(&YOU_CONTROL_A_KAVU),
            ),
        ])),
    ])
    .casting(&[CastingOption::Warp(mana("{1}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
