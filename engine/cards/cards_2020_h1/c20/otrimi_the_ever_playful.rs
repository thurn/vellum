// Generated from the card store by `just card header`: notes go below the end marker.
//! Otrimi, the Ever-Playful {3}{B}{G}{U}
//! Legendary Creature — Nightmare Beast, 6/6
//!
//! Mutate {1}{B}{G}{U} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Trample
//! Whenever this creature deals combat damage to a player, return target creature card with mutate
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtrimiTheEverPlayful
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::HasMutate, Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{1}{B}{G}{U}"), 0)])
    .card();
