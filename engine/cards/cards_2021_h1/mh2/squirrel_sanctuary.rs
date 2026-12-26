// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Sanctuary {G}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 green Squirrel creature token.
//! Whenever a nontoken creature you control dies, you may pay {1}. If you do, return this
//! enchantment to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Squirrel Sanctuary
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::SquirrelSanctuary
    .abilities(&[
        when_enters(&create_tokens(you(), &SQUIRREL, 1)),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SANCTUARY: &str = Card::SquirrelSanctuary;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Squirrel Sanctuary returns to hand when its owner pays after a creature dies",
    )
    .battlefield(P0, &[SANCTUARY, Card::Forest, Prop::Vanilla])
    .battlefield(P1, &[Prop::GreenCreature])
    .actions(&[
        ME.attacks_with(Prop::Vanilla),
        THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, SANCTUARY, 1),
    ])];
}
