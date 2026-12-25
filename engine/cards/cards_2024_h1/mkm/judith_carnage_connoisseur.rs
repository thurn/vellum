// Generated from the card store by `just card header`: notes go below the end marker.
//! Judith, Carnage Connoisseur {3}{B}{R}
//! Legendary Creature — Human Shaman, 3/4
//!
//! Whenever you cast an instant or sorcery spell, choose one —
//! • That spell gains deathtouch and lifelink.
//! • Create a 2/2 red Imp creature token with "When this token dies, it deals 2 damage to each
//! opponent."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static IMP: CardDef = Token::ImpToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&deal_damage_to(each_opponent(), 2))])
    .card();

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
            Duration::Indefinite,
        ),
        &[],
    ),
    Mode::new(&create_tokens(you(), &IMP, 1), &[]),
]);

pub static CARD: CardDef = Printed::JudithCarnageConnoisseur
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).choosing(&MODES),
    ])
    .card()
    .creating(&[&IMP]);
