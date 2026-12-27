// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Demon {3}{B}{B}
//! Creature — Demon, 4/4
//!
//! Sacrifice a Human: Transform this creature. Activate only as a sorcery.
//!
//! Archdemon of Greed
//! Creature — Demon, 9/9
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice a Human. If you can't, tap this creature and it deals
//! 9 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RavenousDemon,
    PrintedShape::RavenousDemon,
    &[
        Printed::RavenousDemon.abilities(&[Ability::activated(Cost::of(
            mana(""),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Human))],
        ))
        .as_a_sorcery()
        .effect(&transform(this()))]),
        Printed::ArchdemonOfGreed
            .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        sacrifice_chosen(you(), Filter::Subtype(Subtype::Human), 1),
                        if_then(
                            Condition::Not(&Condition::Did),
                            &sequence(&[Effect::Tap(this()), deal_damage_to(you(), 9)]),
                        ),
                    ]),
                ),
            ]),
    ],
);
