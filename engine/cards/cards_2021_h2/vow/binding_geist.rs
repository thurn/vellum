// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Geist {2}{U}
//! Creature — Spirit, 3/1
//!
//! Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of
//! turn.
//! Disturb {1}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Spectral Binding
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -2/-0.
//! If Spectral Binding would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BindingGeist,
    PrintedShape::BindingGeist,
    &[
        Printed::BindingGeist
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ))
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(-2, 0)],
                    Duration::EndOfTurn,
                ))])
            .casting(&[CastingOption::Disturb(mana("{1}{U}"))]),
        Printed::SpectralBinding
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::ModifyPt(-2, 0)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Spectral Binding"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{U}"))])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])]),
    ],
);
