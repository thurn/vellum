// Generated from the card store by `just card header`: notes go below the end marker.
//! Cormela, Glamour Thief {1}{U}{B}{R}
//! Legendary Creature — Vampire Rogue, 2/4
//!
//! Haste
//! {1}, {T}: Add {U}{B}{R}. Spend this mana only to cast instant and/or sorcery spells.
//! When Cormela dies, return up to one target instant or sorcery card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::CormelaGlamourThief
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
            ],
        )
        .spent_only(&INSTANTS_AND_SORCERIES),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
