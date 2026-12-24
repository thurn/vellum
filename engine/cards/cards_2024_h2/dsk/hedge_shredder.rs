// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedge Shredder {2}{G}{G}
//! Artifact — Vehicle, 5/5
//!
//! Whenever this Vehicle attacks, you may mill two cards.
//! Whenever one or more land cards are put into your graveyard from your library, put them onto the
//! battlefield tapped.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_MILLED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Library),
    },
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::HedgeShredder
    .abilities(&[
        whenever_attacks(&may(you(), &mill(you(), 2))),
        Ability::triggered(&LANDS_MILLED).effect(&put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(Objects::TriggeredOn)
        })),
        Ability::crew(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
