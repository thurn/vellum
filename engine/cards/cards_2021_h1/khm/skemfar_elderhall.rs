// Generated from the card store by `just card header`: notes go below the end marker.
//! Skemfar Elderhall
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {2}{B}{B}{G}, {T}, Sacrifice this land: Up to one target creature you don't control gets -2/-2
//! until end of turn. Create two 1/1 green Elf Warrior creature tokens. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread a37a2eaa4469, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skemfar Elderhall
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::SkemfarElderhall
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &ELF_WARRIOR, 2),
        ])),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
