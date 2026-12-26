// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Waker of the Dead {2}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 4
//!
//! +1: Each player discards a card. Each opponent who can't loses 3 life.
//! −3: Target creature gets -X/-X until end of turn, where X is the number of cards in your
//! graveyard.
//! −7: You get an emblem with "At the beginning of combat on your turn, put target creature card
//! from a graveyard onto the battlefield under your control. It gains haste."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static EMBLEM: CardDef = card(
    "Liliana, Waker of the Dead Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::You,
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sequence(&[
        put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::Indefinite,
        ),
    ]))])],
);

pub static CARD: CardDef = Printed::LilianaWakerOfTheDead
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            discard(each_player(), 1),
            lose_life(Players::OpponentsUnable, 3),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Count(&graveyard_of(&Players::You)),
                    &Amount::Count(&graveyard_of(&Players::You)),
                )],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
