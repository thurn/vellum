// Generated from the card store by `just card header`: notes go below the end marker.
//! Increasing Vengeance {R}{R}
//! Instant
//!
//! Copy target instant or sorcery spell you control. If this spell was cast from a graveyard, copy
//! that spell twice instead. You may choose new targets for the copies.
//! Flashback {3}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_SPELL: Filter = Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::IncreasingVengeance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, YOUR_SPELL))
        .effect(&if_else(
            Condition::CastFrom(Objects::This, Zone::Graveyard),
            &copy_spell_times(target(), Amount::Fixed(2)),
            &copy_spell(target()),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}{R}"),
        parts: &[],
    }])
    .card();
