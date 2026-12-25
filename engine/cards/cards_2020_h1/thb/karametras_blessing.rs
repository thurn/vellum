// Generated from the card store by `just card header`: notes go below the end marker.
//! Karametra's Blessing {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's an enchanted creature or enchantment
//! creature, it also gains hexproof and indestructible until end of turn. (It can't be the target
//! of spells or abilities your opponents control. Damage and effects that say "destroy" don't
//! destroy it.)
// End of the generated card header.
// Provisional (unread ec5cec98c2a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KarametrasBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Enchanted { ours: false },
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::ENCHANTMENT),
                            Filter::Types(Types::CREATURE),
                        ]),
                    ]),
                ),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (2, Reference::It)])])
    .card();
