// Generated from the card store by `just card header`: notes go below the end marker.
//! Yggdrasil, Rebirth Engine {3}
//! Legendary Artifact
//!
//! When Yggdrasil enters, exile all creature cards from your graveyard.
//! {T}: Exile the top three cards of your library.
//! {4}, {T}: Put a creature card exiled with Yggdrasil onto the battlefield under your control. It
//! gains haste until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card exiled with Yggdrasil".
const EXILED_CREATURE_CARD: Objects = matching(&exiled_with_this(), creature());

pub static CARD: CardDef = Printed::YggdrasilRebirthEngine
    .abilities(&[
        when_enters(&exile_linked(cards_in(
            Zone::Graveyard,
            &Players::You,
            creature(),
        ))),
        Ability::activated(Cost::TAP).effect(&exile_linked(top_of_library(&Players::You, 3))),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&sequence(&[
                choose(
                    you(),
                    EXILED_CREATURE_CARD,
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
