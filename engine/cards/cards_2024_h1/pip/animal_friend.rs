// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Friend {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, create a 1/1 green Squirrel creature
//! token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature
//! other than Animal Friend."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CounteredTokens;

// Token printings as made by: Animal Friend
static SQUIRREL: CardDef = Token::SquirrelToken.card();

/// "Each Aura and Equipment attached to this creature other than Animal Friend", where the
/// creature has the ability and Animal Friend granted it.
const OTHERS: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::AttachedTo(&Objects::This),
    Filter::Not(&Filter::OneOf(&Objects::Granter)),
]);

pub static CARD: CardDef = Printed::AnimalFriend
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[whenever_attacks(&Effect::CreateTokensWithCounters(
        &CounteredTokens {
            player: you(),
            token: &SQUIRREL,
            count: Amount::Fixed(1),
            kind: CounterKind::PlusOne,
            counters: Amount::Count(&permanents(OTHERS)),
        },
    ))])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAR: &str = Prop::GreenCreature;
    const BLADE: &str = Prop::Equipment;

    /// The Squirrel counts the Equipment and not Animal Friend, which granted the ability.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the Squirrel gets a counter for the Equipment and none for Animal Friend",
    )
    .battlefield(P0, &[BEAR, BLADE, Card::Forest, Card::Forest, Card::Forest])
    .hand(P0, &[Card::AnimalFriend])
    .actions(&[
        ME.activates(BLADE, 1),
        Resolve,
        ME.casts(Card::AnimalFriend),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEAR),
        Resolve,
        ME.controls("Squirrel Token", 1),
        ME.counters("Squirrel Token", CounterKind::PlusOne, 1),
    ])];
}
