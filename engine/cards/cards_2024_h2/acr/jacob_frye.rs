// Generated from the card store by `just card header`: notes go below the end marker.
//! Jacob Frye {2}{B}
//! Legendary Creature — Human Assassin, 3/2
//!
//! Partner with Evie Frye (When this creature enters, target player may put Evie into their hand
//! from their library, then shuffle.)
//! Whenever one or more Assassins you control deal combat damage to a player, exile up to one
//! target Assassin card or card with freerunning from your graveyard. If you do, copy it. You may
//! cast the copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacobFrye
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Evie Frye")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Evie Frye"))),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[Filter::Subtype(Subtype::Assassin), yours()]),
            Players::EachPlayer,
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[Filter::Subtype(Subtype::Assassin), Filter::HasFreerunning]),
                yours(),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                if_you_do(),
                // The copy is cast for its costs: the text does not make it free.
                &Effect::MayCast {
                    player: Players::You,
                    card: those(),
                    terms: &CastTerms::PLAIN,
                    free_below: None,
                    copy: true,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ),
        ])),
    ])
    .card();
