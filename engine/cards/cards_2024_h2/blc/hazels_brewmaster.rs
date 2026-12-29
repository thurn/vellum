// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazel's Brewmaster {3}{B}
//! Creature — Squirrel Warlock, 3/4
//!
//! Menace
//! Whenever this creature enters or attacks, exile up to one target card from a graveyard and
//! create a Food token.
//! Foods you control have all activated abilities of all creature cards exiled with this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Types(Types::CREATURE)),
    which: Lends::Activated,
};

static EXILE_AND_FOOD: Effect =
    sequence(&[exile_linked(target()), create_tokens(you(), &FOOD, 1)]);

pub static CARD: CardDef = Printed::HazelsBrewmaster
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&EXILE_AND_FOOD),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&EXILE_AND_FOOD)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Food),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&FOOD]);
