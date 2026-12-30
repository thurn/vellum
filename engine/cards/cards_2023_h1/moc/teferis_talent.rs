// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Talent {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[−12]: You get an emblem with 'You may activate loyalty abilities of
//! planeswalkers you control on any player's turn any time you could cast an instant.'"
//! Whenever you draw a card, put a loyalty counter on enchanted planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may activate loyalty abilities of planeswalkers you control on any player's turn any time
/// you could cast an instant."
static AS_AN_INSTANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ActivateLoyaltyAbilities(permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]))),
    when: When::AsInstant,
};

static EMBLEM: CardDef = card(
    "Teferi's Talent Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&AS_AN_INSTANT)])],
);

pub static CARD: CardDef = Printed::TeferisTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::Loyalty,
            1,
        )),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-12)).effect(&get_emblem(you(), &EMBLEM))])
    .card()
    .creating(&[&EMBLEM]);
