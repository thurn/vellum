// Generated from the card store by `just card header`: notes go below the end marker.
//! Octavia, Living Thesis {8}{U}{U}
//! Legendary Creature — Elemental Octopus, 8/8
//!
//! This spell costs {8} less to cast if you have eight or more instant and/or sorcery cards in your
//! graveyard.
//! Ward {8}
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature has base
//! power and toughness 8/8 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OctaviaLivingThesis
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(8),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
        Ability::ward(Cost::mana(mana("{8}"))),
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(8),
                    &Amount::Fixed(8),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
