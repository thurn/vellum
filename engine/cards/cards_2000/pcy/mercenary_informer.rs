// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercenary Informer {2}{W}
//! Creature — Human Rebel Mercenary, 2/1
//!
//! This creature can't be the target of black spells or abilities from black sources.
//! {2}{W}: Put target nontoken Mercenary on the bottom of its owner's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::MercenaryInformer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(Objects::This, Filter::Colors(Colors::BLACK)),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Mercenary),
                    Filter::Not(&Filter::Token),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
