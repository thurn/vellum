// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidar Jabari of Zhalfir {1}{W}{U}{B}
//! Legendary Creature — Human Knight, 4/3
//!
//! Eminence — Whenever you attack with one or more Knights, if Sidar Jabari is in the command zone
//! or on the battlefield, draw a card, then discard a card.
//! Flying, first strike
//! Whenever Sidar Jabari deals combat damage to a player, return target Knight creature card from
//! your graveyard to the battlefield.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Declared;

pub static CARD: CardDef = Printed::SidarJabariOfZhalfir
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Knight),
                    Declared::ANY,
                )
            },
        )
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
        .eminence(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Knight),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Eminence")])
    .wordings(&[Wording::of(0).short_name(), Wording::of(1).short_name()])
    .card();
