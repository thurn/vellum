// Generated from the card store by `just card header`: notes go below the end marker.
//! Nerd Rage {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw two cards.
//! Enchanted creature has "You have no maximum hand size" and "Whenever this creature attacks, if
//! you have ten or more cards in hand, it gets +10/+10 until end of turn."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TEN_CARDS_IN_HAND: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
    Comparison::AtLeast,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::NerdRage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
    ])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&TEN_CARDS_IN_HAND)
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(10, 10)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
