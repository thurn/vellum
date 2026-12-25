// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawtusk Demolisher {4}{G}{G}
//! Creature — Beast, 6/6
//!
//! Mutate {3}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Trample
//! Whenever this creature mutates, destroy target noncreature permanent. Its controller creates a
//! 3/3 green Beast creature token.
// End of the generated card header.
// Provisional (unread cfaeada445b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sawtusk Demolisher
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::SawtuskDemolisher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(controller_of(nth_target(0)), &BEAST, 1),
            ])),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{G}"), 1)])
    .card()
    .creating(&[&BEAST]);
