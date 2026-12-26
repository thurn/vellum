// Generated from the card store by `just card header`: notes go below the end marker.
//! Nethroi, Apex of Death {2}{W}{B}{G}
//! Legendary Creature — Cat Nightmare Beast, 5/5
//!
//! Mutate {4}{G/W}{B}{B} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Deathtouch, lifelink
//! Whenever this creature mutates, return any number of target creature cards with total power 10
//! or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NethroiApexOfDeath
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(
                &TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .total_at_most(Stat::Power, &Amount::Fixed(10)),
            )
            .effect(&return_to_battlefield(target())),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{4}{G/W}{B}{B}"), 1)])
    .card();
