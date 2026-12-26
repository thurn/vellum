// Generated from the card store by `just card header`: notes go below the end marker.
//! Katilda, Dawnhart Martyr {1}{W}{W}
//! Legendary Creature — Spirit Warlock, */*
//!
//! Flying, lifelink, protection from Vampires
//! Katilda's power and toughness are each equal to the number of permanents you control that are
//! Spirits and/or enchantments.
//! Disturb {3}{W}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Katilda's Rising Dawn
//! Legendary Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying, lifelink, and protection from Vampires, and it gets +X/+X, where
//! X is the number of permanents you control that are Spirits and/or enchantments.
//! If Katilda's Rising Dawn would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KatildaDawnhartMartyr,
    PrintedShape::KatildaDawnhartMartyr,
    &[
        Printed::KatildaDawnhartMartyr
            .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: this(),
                    condition: None,
                    modifications: &[Modification::AddProtection(Protection::From(
                        &Filter::Subtype(Subtype::Vampire),
                    ))],
                }),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::AnyOf(&[
                                Filter::Subtype(Subtype::Spirit),
                                Filter::Types(Types::ENCHANTMENT),
                            ]),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::AnyOf(&[
                                Filter::Subtype(Subtype::Spirit),
                                Filter::Types(Types::ENCHANTMENT),
                            ]),
                            Filter::Whose(&Players::You),
                        ]))),
                    )],
                }),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{W}{W}"))]),
        Printed::KatildasRisingDawn
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[
                        Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
                        Modification::AddProtection(Protection::From(&Filter::Subtype(
                            Subtype::Vampire,
                        ))),
                        Modification::pt_by(
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::AnyOf(&[
                                    Filter::Subtype(Subtype::Spirit),
                                    Filter::Types(Types::ENCHANTMENT),
                                ]),
                                Filter::Whose(&Players::You),
                            ]))),
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::AnyOf(&[
                                    Filter::Subtype(Subtype::Spirit),
                                    Filter::Types(Types::ENCHANTMENT),
                                ]),
                                Filter::Whose(&Players::You),
                            ]))),
                            PtSigns::Plus,
                        ),
                    ],
                })
                .where_x(),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Katilda's Rising Dawn"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{W}{W}"))])
            .wordings(&[
                Wording::of(1)
                    .joined(&[Join::And])
                    .refers(&[(1, Reference::It)]),
                Wording::of(2).refers(&[(1, Reference::It)]),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
