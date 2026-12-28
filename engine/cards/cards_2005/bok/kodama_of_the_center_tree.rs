// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama of the Center Tree {4}{G}
//! Legendary Creature — Spirit, */*
//!
//! Kodama of the Center Tree's power and toughness are each equal to the number of Spirits you
//! control.
//! Kodama of the Center Tree has soulshift X, where X is the number of Spirits you control. (When
//! this creature dies, you may return target Spirit card with mana value X or less from your
//! graveyard to your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPIRITS_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Spirit),
    Filter::Whose(&Players::You),
]);

/// "The number of Spirits you control", as the characteristic-defining ability reads it.
const SPIRITS: Amount = Amount::Count(&permanents(SPIRITS_YOU_CONTROL));

/// Soulshift's X, counted as this left the battlefield, so it counts itself.
const SPIRITS_AS_IT_LEFT: Amount = Amount::WerePermanents(&SPIRITS_YOU_CONTROL);

static SOULSHIFT_TARGET: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Subtype(Subtype::Spirit),
    Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::AtMost,
        value: StatValue::Amount(&SPIRITS_AS_IT_LEFT),
    },
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::KodamaOfTheCenterTree
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&SPIRITS, &SPIRITS)],
        }),
        Ability::soulshift_x(&SOULSHIFT_TARGET),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KODAMA: &str = Card::KodamaOfTheCenterTree;
    const KAMI: &str = Card::KamiOfOldStone;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Kodama of the Center Tree counts itself and returns itself with five Spirits",
    )
    .interaction(&[Card::Damn, KAMI])
    .hand(P0, &[Card::Damn])
    .battlefield(
        P0,
        &[Card::Swamp, Card::Swamp, KODAMA, KAMI, KAMI, KAMI, KAMI],
    )
    .actions(&[
        ME.casts(Card::Damn),
        ME.targets(KODAMA),
        Resolve,
        ME.has(Zone::Graveyard, KODAMA, 1),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, KODAMA, 1),
    ])];
}
