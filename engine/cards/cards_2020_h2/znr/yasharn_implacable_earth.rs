// Generated from the card store by `just card header`: notes go below the end marker.
//! Yasharn, Implacable Earth {2}{G}{W}
//! Legendary Creature — Elemental Boar, 4/4
//!
//! When Yasharn enters, search your library for a basic Forest card and a basic Plains card, reveal
//! those cards, put them into your hand, then shuffle.
//! Players can't pay life or sacrifice nonland permanents to cast spells or activate abilities.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YasharnImplacableEarth
    .abilities(&[
        when_enters(&Effect::Search {
            player: Players::You,
            filter: Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Subtype(Subtype::Forest),
                ]),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Subtype(Subtype::Plains),
                ]),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealOneOfEachToHand,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ForbidManaLifeAndNonlandSacrifice,
            when: When::Never,
        }),
    ])
    .card();
