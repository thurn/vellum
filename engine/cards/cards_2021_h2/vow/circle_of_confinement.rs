// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Confinement {1}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature an opponent controls with mana value 3 or
//! less until this enchantment leaves the battlefield.
//! Whenever an opponent casts a Vampire spell with the same name as a card exiled with this
//! enchantment, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent casts a Vampire spell with the same name as a card exiled with this enchantment".
static CASTS_AN_EXILED_NAME: Trigger = Trigger::casts(
    Players::EachOpponent,
    Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::SameNameAs(&Objects::ExiledWithThis),
    ]),
);

pub static CARD: CardDef = Printed::CircleOfConfinement
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::triggered(&CASTS_AN_EXILED_NAME).effect(&gain_life(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CIRCLE: &str = Card::CircleOfConfinement;
    const VAMPIRE: &str = Card::GuulDrazVampire;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "An opponent casts a Vampire with the name of the one Circle of Confinement exiled",
        )
        .interaction(&[VAMPIRE])
        .battlefield(P0, &[Card::Plains, Card::Plains])
        .hand(P0, &[CIRCLE])
        .battlefield(P1, &[VAMPIRE, Card::Swamp])
        .hand(P1, &[VAMPIRE])
        .actions(&[
            ME.casts(CIRCLE),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, VAMPIRE, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(VAMPIRE),
            Resolve,
            ME.life(22),
            Resolve,
            THEM.controls(VAMPIRE, 1),
        ]),
        Scenario::new(
            "A creature that is no Vampire has the name of the one Circle of Confinement exiled",
        )
        .battlefield(P0, &[Card::Plains, Card::Plains])
        .hand(P0, &[CIRCLE])
        .battlefield(P1, &[ELK, Card::Island, Card::Island])
        .hand(P1, &[ELK])
        .actions(&[
            ME.casts(CIRCLE),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ELK),
            Resolve,
            THEM.controls(ELK, 1),
            ME.life(20),
        ]),
    ];
}
