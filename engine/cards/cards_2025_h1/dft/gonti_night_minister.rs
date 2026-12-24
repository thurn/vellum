// Generated from the card store by `just card header`: notes go below the end marker.
//! Gonti, Night Minister {2}{B}{B}
//! Legendary Creature — Aetherborn Rogue, 3/4
//!
//! Whenever a player casts a spell they don't own, that player creates a Treasure token.
//! Whenever a creature deals combat damage to one of your opponents, its controller looks at the
//! top card of that opponent's library and exiles it face down. They may play that card for as long
//! as it remains exiled. Mana of any type can be spent to cast a spell this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::GontiNightMinister
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::Not(&Filter::OwnedByController),
        ))
        .effect(&create_tokens(that_player(), &TREASURE, 1)),
        Ability::triggered(
            &Trigger::deals_damage(
                vellum_card::Subject::A(creature()),
                vellum_card::Dealing::Combat,
                vellum_card::DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&sequence(&[
            dig_face_down(ITS_CONTROLLER, &Players::ThatPlayer, 1, 1),
            permit_cast(
                ITS_CONTROLLER,
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
