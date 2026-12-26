// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Reflection {1}{U}
//! Instant
//!
//! Choose target nonlegendary creature. The next time one or more creatures or planeswalkers enter
//! this turn, they enter as copies of the chosen creature.
//! Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_COPIES: Replacement = Replacement::next_enter_as_copies_of(
    &Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    target(),
);

pub static CARD: CardDef = Printed::MysticReflection
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                creature(),
            ])))
            .effect(&replace_until(&AS_COPIES, Duration::EndOfTurn)),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{U}"))])
    .card();
