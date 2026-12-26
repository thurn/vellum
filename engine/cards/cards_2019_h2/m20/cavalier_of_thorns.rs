// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalier of Thorns {2}{G}{G}{G}
//! Creature — Elemental Knight, 5/6
//!
//! Reach
//! When this creature enters, reveal the top five cards of your library. Put a land card from among
//! them onto the battlefield and the rest into your graveyard.
//! When this creature dies, you may exile it. If you do, put another target card from your
//! graveyard on top of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalierOfThorns
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: false,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(TargetKind::GraveyardCard, Filter::Whose(&Players::You)).other(),
            )
            .effect(&sequence(&[
                may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
                if_then(
                    Condition::Did,
                    &put_into_library(target(), LibraryPosition::Top),
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
