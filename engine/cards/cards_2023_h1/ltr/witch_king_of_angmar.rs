// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch-king of Angmar {3}{B}{B}
//! Legendary Creature — Wraith Noble, 5/3
//!
//! Flying
//! Whenever one or more creatures deal combat damage to you, each opponent sacrifices a creature of
//! their choice that dealt combat damage to you this turn. The Ring tempts you.
//! Discard a card: Witch-king of Angmar gains indestructible until end of turn. Tap him.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchKingOfAngmar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::combat_damage_batch(creature(), Players::You)).effect(
            &sequence(&[
                sacrifice_chosen(
                    each_opponent(),
                    Filter::All(&[creature(), Filter::DealtCombatDamageToYouThisTurn]),
                    1,
                ),
                ring_tempts(you()),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
