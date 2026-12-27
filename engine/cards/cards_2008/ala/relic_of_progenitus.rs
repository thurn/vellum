// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic of Progenitus {1}
//! Artifact
//!
//! {T}: Target player exiles a card from their graveyard.
//! {1}, Exile this artifact: Exile all graveyards. Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicOfProgenitus
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    cards_in(Zone::Graveyard, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::This(CostAction::Exile)])).effect(
            &sequence(&[
                exile(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                }),
                draw(you(), 1),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
