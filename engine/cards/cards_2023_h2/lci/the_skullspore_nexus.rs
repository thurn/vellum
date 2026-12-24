// Generated from the card store by `just card header`: notes go below the end marker.
//! The Skullspore Nexus {6}{G}{G}
//! Legendary Artifact
//!
//! This spell costs {X} less to cast, where X is the greatest power among creatures you control.
//! Whenever one or more nontoken creatures you control die, create a green Fungus Dinosaur creature
//! token with base power and toughness each equal to the total power of those creatures.
//! {2}, {T}: Double target creature's power until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[creature(), yours()]));

const NONTOKEN_CREATURE_YOU_CONTROL: Filter = Filter::All(&[nontoken(), creature(), yours()]);

static FUNGUS_DINOSAUR: CardDef = Token::FungusDinosaurToken
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "A green Fungus Dinosaur creature token with base power and toughness each equal to the total
/// power of those creatures", which the trigger adds up as they die.
static SIZED_FUNGUS_DINOSAUR: SizedTokens = SizedTokens {
    player: Players::You,
    token: &FUNGUS_DINOSAUR,
    count: Amount::Fixed(1),
    size: Amount::Carried,
};

pub static CARD: CardDef = Printed::TheSkullsporeNexus
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Greatest(
            Stat::Power,
            &CREATURES_YOU_CONTROL,
        )))
        .on_the_stack()
        .where_x(),
        Ability::triggered(&Trigger::dies_totaling_power(NONTOKEN_CREATURE_YOU_CONTROL))
            .effect(&Effect::CreateSizedTokens(&SIZED_FUNGUS_DINOSAUR)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: false,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FUNGUS_DINOSAUR]);
