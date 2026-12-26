// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Hunger {3}{B}{B}
//! Instant
//!
//! Destroy target creature.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you
//! gain 2 life.
// End of the generated card header.
// Provisional (unread f29a8bcabc91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
                &gain_life(you(), 2),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
