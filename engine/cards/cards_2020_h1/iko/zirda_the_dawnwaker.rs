// Generated from the card store by `just card header`: notes go below the end marker.
//! Zirda, the Dawnwaker {1}{R/W}{R/W}
//! Legendary Creature — Elemental Fox, 3/3
//!
//! Companion — Each permanent card in your starting deck has an activated ability. (If this card is
//! your chosen companion, you may put it into your hand from outside the game for {3} as a
//! sorcery.)
//! Abilities you activate that aren't mana abilities cost {2} less to activate. This effect can't
//! reduce the mana in that cost to less than one mana.
//! {1}, {T}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHEAPER_ABILITIES: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 2,
        min_mana: 1,
        more: 0,
        only: CostedAbilities::Any,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::ZirdaTheDawnwaker
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Types(Types::PERMANENT),
            has: Filter::HasActivatedAbility,
        }),
        Ability::rule_change(&CHEAPER_ABILITIES),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
