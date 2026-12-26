// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Grafkeeper {W}{U}
//! Creature — Human Peasant, 2/1
//!
//! When this creature enters, mill two cards.
//! Whenever you cast a spell from your graveyard, tap target creature you don't control.
//! Disturb {1}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Departed Soulkeeper
//! Creature — Spirit, 3/1
//!
//! Flying
//! This creature can block only creatures with flying.
//! If Departed Soulkeeper would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DevotedGrafkeeper,
    PrintedShape::DevotedGrafkeeper,
    &[
        Printed::DevotedGrafkeeper
            .abilities(&[
                when_enters(&mill(you(), 2)),
                Ability::triggered(
                    &const {
                        Trigger::casts_from(
                            Players::You,
                            Filter::Owned(&Players::You),
                            Zone::Graveyard,
                        )
                    },
                )
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ))
                .effect(&Effect::Tap(target())),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{W}{U}"))]),
        Printed::DepartedSoulkeeper
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BlocksOnly {
                        blockers: Objects::This,
                        attackers: &Filter::Keywords(Keywords::FLYING),
                    },
                    when: When::AsUsual,
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Departed Soulkeeper"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{W}{U}"))])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])]),
    ],
);
