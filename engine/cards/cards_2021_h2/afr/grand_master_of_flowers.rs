// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Master of Flowers {2}{W}{W}
//! Legendary Planeswalker — Bahamut, loyalty 3
//!
//! As long as Grand Master of Flowers has seven or more loyalty counters on him, he's a 7/7 Dragon
//! God creature with flying and indestructible.
//! +1: Target creature without first strike, double strike, or vigilance can't attack or block
//! until your next turn.
//! +1: Search your library and/or graveyard for a card named Monk of the Open Hand, reveal it, and
//! put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CANT_ATTACK: Effect = change_rule(
    &RuleChange {
        players: Players::You,
        what: Governed::Attack(target()),
        when: When::Never,
    },
    Duration::UntilYourNextTurn,
);

const CANT_BLOCK: Effect = change_rule(
    &RuleChange {
        players: Players::You,
        what: Governed::Block(target()),
        when: When::Never,
    },
    Duration::UntilYourNextTurn,
);

pub static CARD: CardDef = Printed::GrandMasterOfFlowers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Loyalty),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Dragon),
                Modification::AddSubtype(Subtype::God),
                Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE)),
            ],
        }),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FIRST_STRIKE)),
                    Filter::Not(&Filter::Keywords(Keywords::DOUBLE_STRIKE)),
                    Filter::Not(&Filter::Keywords(Keywords::VIGILANCE)),
                ]),
            ))
            .effect(&sequence(&[CANT_ATTACK, CANT_BLOCK])),
        Ability::activated(Cost::loyalty(1)).effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Monk of the Open Hand"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        }),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
