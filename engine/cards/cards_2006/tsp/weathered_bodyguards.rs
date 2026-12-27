// Generated from the card store by `just card header`: notes go below the end marker.
//! Weathered Bodyguards {5}{W}
//! Creature — Human Soldier, 2/5
//!
//! As long as this creature is untapped, all combat damage that would be dealt to you by unblocked
//! creatures is dealt to this creature instead.
//! Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All combat damage that would be dealt to you by unblocked creatures".
static TO_YOU_BY_UNBLOCKED: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};

/// "As long as this creature is untapped".
static UNTAPPED: Condition = Condition::Is(Objects::This, Filter::Not(&Filter::Tapped));

pub static CARD: CardDef = Printed::WeatheredBodyguards
    .abilities(
        &[Ability::replacing(&Replacement::redirects_damage_matching(
            &TO_YOU_BY_UNBLOCKED,
            Objects::This,
        ))
        .only_if(&UNTAPPED)],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}")))])
    .card();
