// Generated from the card store by `just card header`: notes go below the end marker.
//! Destiny Spinner {1}{G}
//! Enchantment Creature — Human, 2/3
//!
//! Creature and enchantment spells you control can't be countered.
//! {3}{G}: Target land you control becomes an X/X Elemental creature with trample and haste until
//! end of turn, where X is the number of enchantments you control. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTMENTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::DestinySpinner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            }),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&ENCHANTMENTS, &ENCHANTMENTS),
                        Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
