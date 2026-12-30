// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebel Informer {2}{B}
//! Creature — Human Mercenary Rebel, 1/2
//!
//! This creature can't be the target of white spells or abilities from white sources.
//! {3}: Put target nontoken Rebel on the bottom of its owner's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::RebelInformer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(Objects::This, Filter::Colors(Colors::WHITE)),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Rebel),
                    Filter::Not(&Filter::Token),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
