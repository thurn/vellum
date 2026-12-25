// Generated from the card store by `just card header`: notes go below the end marker.
//! Recommission {1}{W}
//! Sorcery
//!
//! Return target artifact or creature card with mana value 3 or less from your graveyard to the
//! battlefield. If a creature enters this way, it enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static RETURNED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
    changed: &[],
    attacking_if: None,
    counters_if: Some(Types::CREATURE),
};

pub static CARD: CardDef = Printed::Recommission
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&put_onto_battlefield(&RETURNED))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
