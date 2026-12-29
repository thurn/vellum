// Generated from the card store by `just card header`: notes go below the end marker.
//! E. Honda, Sumo Champion {4}{W}{W}
//! Legendary Creature — Human Warrior, 0/7
//!
//! Sumo Spirit — During your turn, each creature assigns combat damage equal to its toughness
//! rather than its power.
//! Hundred Hand Slap — Whenever E. Honda, Sumo Champion attacks, up to one hundred target creatures
//! each get +0/+X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SUMO_SPIRIT: RuleChange = assigns_combat_damage(permanents(creature()), Assigns::Toughness);

pub static CARD: CardDef = Printed::EHondaSumoChampion
    .abilities(&[
        Ability::rule_change(&SUMO_SPIRIT).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&Trigger::ATTACKS)
            .targeting(&[TargetSpec::up_to(100, TargetKind::Permanent, creature())])
            .effect(&modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &Amount::Fixed(0),
                    toughness: &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                    signs: PtSigns::Plus,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Sumo Spirit"),
        FlavorWord::new(1, "Hundred Hand Slap"),
    ])
    .card();
