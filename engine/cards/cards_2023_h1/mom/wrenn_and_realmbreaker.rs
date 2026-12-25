// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrenn and Realmbreaker {1}{G}{G}
//! Legendary Planeswalker — Wrenn, loyalty 4
//!
//! Lands you control have "{T}: Add one mana of any color."
//! +1: Up to one target land you control becomes a 3/3 Elemental creature with vigilance, hexproof,
//! and haste until your next turn. It's still a land.
//! −2: Mill three cards. You may put a permanent card from among the milled cards into your hand.
//! −7: You get an emblem with "You may play lands and cast permanent spells from your graveyard."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrennAndRealmbreaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddKeywords(
                            Keywords::VIGILANCE
                                .union(Keywords::HEXPROOF)
                                .union(Keywords::HASTE),
                        ),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::UntilYourNextTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::UntilYourNextTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            mill(you(), 3),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card()
    .creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Wrenn and Realmbreaker Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::Types(Types::PERMANENT),
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
