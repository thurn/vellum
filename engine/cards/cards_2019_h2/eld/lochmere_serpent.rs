// Generated from the card store by `just card header`: notes go below the end marker.
//! Lochmere Serpent {4}{U}{B}
//! Creature — Serpent, 7/7
//!
//! Flash
//! {U}, Sacrifice an Island: This creature can't be blocked this turn.
//! {B}, Sacrifice a Swamp: You gain 1 life and draw a card.
//! {U}{B}: Exile five target cards from an opponent's graveyard. Return this card from your
//! graveyard to your hand. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 9acd5e561174, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LochmereSerpent
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{U}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Island))],
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Swamp))],
        ))
        .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)])),
        Ability::activated(Cost::mana(mana("{U}{B}")))
            .as_a_sorcery()
            .in_graveyard()
            .target(&TargetSpec::exactly(
                5,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[exile(target()), return_to_hand(this())])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
