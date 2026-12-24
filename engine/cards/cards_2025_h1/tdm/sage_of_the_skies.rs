// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Skies {2}{W}
//! Creature — Human Monk, 2/3
//!
//! When you cast this spell, if you've cast another spell this turn, copy this spell. (The copy
//! becomes a token.)
//! Flying, lifelink
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfTheSkies
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&Effect::CopySpell {
            spells: Objects::This,
            count: Amount::Fixed(1),
            except: None,
            new_targets: false,
            controller: Players::You,
        })])
    .card();
