// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Gaea Incarnate
//! Legendary Creature — Elemental Avatar, */*
//!
//! Reach, vigilance, trample, haste
//! Titania's power and toughness are each equal to the number of lands you control.
//! When Titania enters, return all land cards from your graveyard to the battlefield tapped.
//! {3}{G}: Put four +1/+1 counters on target land you control. It becomes a 0/0 Elemental creature
//! with haste. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::TitaniaGaeaIncarnate,
    PrintedShape::TitaniaGaeaIncarnate,
    &[Printed::TitaniaGaeaIncarnate
        .keywords(
            Keywords::HASTE
                .union(Keywords::REACH)
                .union(Keywords::TRAMPLE)
                .union(Keywords::VIGILANCE),
        )
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[pt_are(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
            }),
            when_enters(&put_onto_battlefield(&PutOnto {
                objects: cards_in(Zone::Graveyard, &Players::You, land()),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
            Ability::activated(Cost::mana(mana("{3}{G}")))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ))
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 4),
                    modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddKeywords(Keywords::HASTE),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Elemental),
                        ],
                        Duration::Indefinite,
                    ),
                    modify(
                        target(),
                        &[Modification::AddTypes(Types::LAND)],
                        Duration::Indefinite,
                    ),
                ])),
        ])
        .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])],
);
