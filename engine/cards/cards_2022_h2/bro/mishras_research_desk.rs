// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Research Desk {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Exile the top two cards of your library. Choose one of them.
//! Until the end of your next turn, you may play that card.
//! Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. Exile it at the
//! beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasResearchDesk
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                exile(top_of_library(&you(), 2)),
                choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
        ),
        Ability::unearth(mana("{1}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
