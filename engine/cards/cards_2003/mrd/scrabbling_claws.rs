// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrabbling Claws {1}
//! Artifact
//!
//! {T}: Target player exiles a card from their graveyard.
//! {1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrabblingClaws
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
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[exile(target()), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
