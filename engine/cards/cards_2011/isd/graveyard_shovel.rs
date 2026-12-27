// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveyard Shovel {2}
//! Artifact
//!
//! {2}, {T}: Target player exiles a card from their graveyard. If it's a creature card, you gain 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveyardShovel
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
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
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &gain_life(you(), 2),
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
