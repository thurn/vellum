// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotesque Hybrid {4}{B}
//! Creature — Zombie, 3/3
//!
//! Whenever this creature deals combat damage to a creature, destroy that creature. It can't be
//! regenerated.
//! Discard a card: This creature gains flying and protection from green and from white until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotesqueHybrid
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy_without_regeneration(that_card())),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
