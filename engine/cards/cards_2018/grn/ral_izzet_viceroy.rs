// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral, Izzet Viceroy {3}{U}{R}
//! Legendary Planeswalker — Ral, loyalty 5
//!
//! +1: Look at the top two cards of your library. Put one of them into your hand and the other into
//! your graveyard.
//! −3: Ral deals damage to target creature equal to the total number of instant and sorcery cards
//! you own in exile and in your graveyard.
//! −8: You get an emblem with "Whenever you cast an instant or sorcery spell, this emblem deals 4
//! damage to any target and you draw two cards."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const INSTANT_OR_SORCERY_CARDS: Amount = Amount::Sum(
    &Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Owned(&Players::You), instant_or_sorcery()]),
    }),
    &Amount::Count(&cards_in(Zone::Graveyard, &Players::You, instant_or_sorcery())),
);
pub static EMBLEM: CardDef = card(
    "Ral, Izzet Viceroy Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            instant_or_sorcery(),
        ))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(4), draw(you(), 2)]))]),
    ],
);
pub static CARD: CardDef = Printed::RalIzzetViceroy
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig_choose(
            you(),
            2,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: INSTANT_OR_SORCERY_CARDS,
            })
            .recipient_first(),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
