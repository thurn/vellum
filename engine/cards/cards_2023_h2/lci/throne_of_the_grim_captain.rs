// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of the Grim Captain {2}
//! Legendary Artifact
//!
//! {T}: Mill two cards.
//! Craft with a Dinosaur, a Merfolk, a Pirate, and a Vampire {4} ({4}, Exile this artifact, Exile
//! the four from among permanents you control and/or cards in your graveyard: Return this card
//! transformed under its owner's control. Craft only as a sorcery.)
//!
//! The Grim Captain
//! Legendary Creature — Skeleton Spirit Pirate, 7/7
//!
//! Menace, trample, lifelink, hexproof
//! Whenever The Grim Captain attacks, each opponent sacrifices a nonland permanent of their choice.
//! Then you may put an exiled creature card used to craft The Grim Captain onto the battlefield
//! under your control tapped and attacking.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

const KINDS: &[Filter] = &[
    Filter::Subtype(Subtype::Dinosaur),
    Filter::Subtype(Subtype::Merfolk),
    Filter::Subtype(Subtype::Pirate),
    Filter::Subtype(Subtype::Vampire),
];

static ATTACKING: PutOnto = PutOnto {
    objects: those(),
    under: Some(Players::You),
    tapped: true,
    linked: false,
    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::ThroneOfTheGrimCaptain,
    PrintedShape::ThroneOfTheGrimCaptain,
    &[
        Printed::ThroneOfTheGrimCaptain.abilities(&[
            Ability::activated(Cost::TAP).effect(&mill(you(), 2)),
            Ability::craft(Cost::of(
                mana("{4}"),
                &CostPart::craft(Chosen::materials_of_each(KINDS)),
            )),
        ]),
        Printed::TheGrimCaptain
            .keywords(
                Keywords::MENACE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::LIFELINK)
                    .union(Keywords::HEXPROOF),
            )
            .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                sacrifice_chosen(each_opponent(), nonland(), 1),
                may_choose(
                    you(),
                    matching(&Objects::ExiledWithThis, creature()),
                    Prompt::new(Purpose::Choose)
                        .places(Place::Battlefield, Place::None)
                        .most(1),
                ),
                put_onto_battlefield(&ATTACKING),
            ]))]),
    ],
);
