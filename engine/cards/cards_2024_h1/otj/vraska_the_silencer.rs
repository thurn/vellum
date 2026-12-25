// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, the Silencer {1}{B}{G}
//! Legendary Creature — Gorgon Assassin, 3/3
//!
//! Deathtouch
//! Whenever a nontoken creature an opponent controls dies, you may pay {1}. If you do, return that
//! card to the battlefield tapped under your control. It's a Treasure artifact with "{T}, Sacrifice
//! this artifact: Add one mana of any color," and it loses all other card types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Return that card to the battlefield tapped under your control. It's a Treasure artifact with
/// "...," and it loses all other card types."
static AS_A_TREASURE: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: Some(Players::You),
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[
        Modification::SetTypes(Types::ARTIFACT),
        Modification::SetSubtype(Subtype::Treasure),
        Modification::grant(0),
    ],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::VraskaTheSilencer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::All(&[
            Filter::Not(&Filter::Token),
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &put_onto_battlefield(&AS_A_TREASURE)),
    ]))])
    .grants(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])
    .card();
