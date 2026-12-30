// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Orb of Dragonkind {2}{G}
//! Artifact
//!
//! {T}: Add {G}. When you spend this mana to cast a Dragon creature spell, it enters with an
//! additional +1/+1 counter on it and gains hexproof until your next turn. (It can't be the target
//! of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WHEN_SPENT_ON_A_DRAGON: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::All(&[creature(), Filter::Subtype(Subtype::Dragon)]),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::JadeOrbOfDragonkind
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&WHEN_SPENT_ON_A_DRAGON),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            enters_with_additional(Objects::TriggeredOn, CounterKind::PlusOne, Amount::Fixed(1)),
            modify(
                Objects::TriggeredOn,
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::UntilYourNextTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you_spend().joined(&[Join::AndShared])])
    .card();
