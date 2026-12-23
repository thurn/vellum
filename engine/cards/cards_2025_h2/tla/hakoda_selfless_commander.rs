// Generated from the card store by `just card header`: notes go below the end marker.
//! Hakoda, Selfless Commander {3}{W}
//! Legendary Creature — Human Warrior Ally, 3/5
//!
//! Vigilance
//! You may look at the top card of your library any time.
//! You may cast Ally spells from the top of your library.
//! Sacrifice Hakoda: Creatures you control get +0/+5 and gain indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HakodaSelflessCommander
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Subtype(Subtype::Ally),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[
                Modification::ModifyPt(0, 5),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
