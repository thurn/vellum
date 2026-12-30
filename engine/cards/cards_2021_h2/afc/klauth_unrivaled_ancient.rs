// Generated from the card store by `just card header`: notes go below the end marker.
//! Klauth, Unrivaled Ancient {5}{R}{G}
//! Legendary Creature — Dragon, 4/4
//!
//! Flying, haste
//! Whenever Klauth attacks, add X mana in any combination of colors, where X is the total power of
//! attacking creatures. Spend this mana only to cast spells. Until end of turn, you don't lose this
//! mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast spells."
static SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "The total power of attacking creatures", whoever controls them.
const ATTACKING_POWER: Amount = Amount::Power(permanents(Filter::All(&[
    Filter::Attacking,
    creature(),
])));

pub static CARD: CardDef = Printed::KlauthUnrivaledAncient
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(
        &add_kept_restricted_mana_in_any_combination(you(), ATTACKING_POWER, &SPELLS),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KLAUTH: &str = Card::KlauthUnrivaledAncient;

    const fn color(color: Colors) -> Action {
        ME.chooses_color(color)
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the mana is split among colors, casts a spell after combat and then empties")
            .battlefield(P0, &[KLAUTH, Prop::Equipment])
            .hand(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.attacks_with(KLAUTH),
                Resolve,
                color(Colors::GREEN),
                color(Colors::WHITE),
                color(Colors::RED),
                color(Colors::BLUE),
                ME.mana(ManaColor::Green, 1),
                ME.mana(ManaColor::Red, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Green, 1),
                ME.can_activate(Prop::Equipment, false),
                ME.casts(Prop::GreenWhiteCreature),
                stack(1),
                ME.mana(ManaColor::Green, 0),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 1),
                advance_to(1, TurnStep::End),
                ME.mana(ManaColor::Blue, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.mana(ManaColor::Blue, 0),
            ]),
        Scenario::new("an attacker returned in response no longer counts")
            .battlefield(P0, &[KLAUTH, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::FlashCreature])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(KLAUTH),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.casts(Prop::Removal),
                THEM.targets(KLAUTH),
                Resolve,
                Resolve,
                color(Colors::BLACK),
                color(Colors::BLACK),
                color(Colors::BLACK),
                ME.mana(ManaColor::Black, 3),
            ]),
    ];
}
