// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Legacy Reforged {5}
//! Legendary Artifact Creature — Golem, */*
//!
//! Karn's power and toughness are each equal to the greatest mana value among artifacts you
//! control.
//! At the beginning of your upkeep, add {C} for each artifact you control. This mana can't be spent
//! to cast nonartifact spells. Until end of turn, you don't lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_ARTIFACTS: Objects =
    permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]));

const GREATEST_MANA_VALUE: Amount = Amount::Greatest(Stat::ManaValue, &YOUR_ARTIFACTS);

static NOT_NONARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = Printed::KarnLegacyReforged
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&GREATEST_MANA_VALUE, &GREATEST_MANA_VALUE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &add_mana_kept_restricted(
                you(),
                ManaColor::Colorless,
                Amount::Count(&YOUR_ARTIFACTS),
                Duration::EndOfTurn,
                &NOT_NONARTIFACT_SPELLS,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Karn and the Equipment make {C}{C} in the upkeep. Player 0 has no other mana, so what they
    /// cast and activate after combat is paid for with it. Karn's own mana value of 5 is the
    /// greatest.
    const KEPT: Scenario =
        Scenario::new("Karn's mana lasts past combat and pays for an artifact spell and an ability")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::KarnLegacyReforged, Prop::Equipment])
            .interaction(&[Card::Bonesplitter])
            .hand(P0, &[Card::Bonesplitter])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.casts(Card::Bonesplitter),
                Resolve,
                ME.controls(Card::Bonesplitter, 1),
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.pt(Card::KarnLegacyReforged, 6, 6),
            ]);

    pub const SCENARIOS: &[Scenario] = &[KEPT];
}
