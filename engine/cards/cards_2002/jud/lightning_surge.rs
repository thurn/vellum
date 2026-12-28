// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Surge {3}{R}{R}
//! Sorcery
//!
//! Lightning Surge deals 4 damage to any target.
//! Threshold — If there are seven or more cards in your graveyard, instead Lightning Surge deals 6
//! damage to that permanent or player and the damage can't be prevented.
//! Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &deal_unpreventable_damage_to_any_target(6),
            &deal_damage_to_any_target(4),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}{R}"),
        parts: &[],
    }])
    .card();
