// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Tome {4}
//! Artifact — Book
//!
//! {5}, {T}: Reveal the top three cards of your library. Target opponent chooses one of those
//! cards. Put that card into your graveyard, then draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(top_of_library(&Players::You, 3)),
                choose(
                    target_player(),
                    Objects::RevealedBy(&Players::You),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Graveyard, Place::None),
                ),
                Effect::PutIntoGraveyard(those()),
                draw(you(), 2),
            ]))],
    )
    .card();
