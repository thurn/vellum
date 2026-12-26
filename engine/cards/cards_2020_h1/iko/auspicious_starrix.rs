// Generated from the card store by `just card header`: notes go below the end marker.
//! Auspicious Starrix {4}{G}
//! Creature — Elk Beast, 6/6
//!
//! Mutate {5}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Whenever this creature mutates, exile cards from the top of your library until you exile X
//! permanent cards, where X is the number of times this creature has mutated. Put those permanent
//! cards onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of times this creature has mutated.
const MUTATIONS: Amount = Amount::TimesMutated(Objects::This);

/// What is exiled and not put onto the battlefield stays in exile (the card's ruling).
pub static CARD: CardDef = Printed::AuspiciousStarrix
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .where_x()
            .effect(&Effect::ExileUntil {
                player: you(),
                matching: ExileMatch::Cards {
                    filter: Filter::Types(Types::PERMANENT),
                    count: MUTATIONS,
                },
                when_found: &put_onto_battlefield(&onto_battlefield(those())),
            }),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{5}{G}"), 1)])
    .card();
