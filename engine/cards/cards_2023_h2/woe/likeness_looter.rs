// Generated from the card store by `just card header`: notes go below the end marker.
//! Likeness Looter {U}{B}
//! Creature — Faerie Shapeshifter, 1/1
//!
//! Flying
//! {T}: Draw a card, then discard a card.
//! {X}: This creature becomes a copy of target creature card in your graveyard with mana value X,
//! except it has flying and this ability. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The copy exception gives the copy this ability, so the printed face and the exception each
/// carry it ([CR 707.9a]): “This ability becomes part of the copiable values for the copy”.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub static CARD: CardDef = Printed::LikenessLooter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        BECOME_COPY,
    ])
    .grants(&[BECOME_COPY])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::FLYING),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

const BECOME_COPY: Ability = Ability::activated(Cost::mana(mana("{X}")))
    .as_a_sorcery()
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        creature(),
        yours(),
        Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
    ])))
    .effect(&become_copy_except(this(), target(), ExceptIx::new(0)));
