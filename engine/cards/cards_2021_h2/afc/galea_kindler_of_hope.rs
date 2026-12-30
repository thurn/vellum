// Generated from the card store by `just card header`: notes go below the end marker.
//! Galea, Kindler of Hope {1}{G}{W}{U}
//! Legendary Creature — Elf Knight, 4/4
//!
//! Vigilance
//! You may look at the top card of your library any time.
//! You may cast Aura and Equipment spells from the top of your library. When you cast an Equipment
//! spell this way, it gains "When this Equipment enters, attach it to target creature you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

pub static CARD: CardDef = Printed::GaleaKindlerOfHope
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
                spells: Filter::AnyOf(&[Filter::Subtype(Subtype::Aura), EQUIPMENT]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::plays_this_way(Players::You, EQUIPMENT)).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::grant(0)],
            Duration::Indefinite,
        )),
    ])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&attach(this(), target()))])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();
