// Generated from the card store by `just card header`: notes go below the end marker.
//! Launch the Fleet {W}
//! Sorcery
//!
//! Strive — This spell costs {1} more to cast for each target beyond the first.
//! Until end of turn, any number of target creatures each gain "Whenever this creature attacks,
//! create a 1/1 white Soldier creature token that's tapped and attacking."
// End of the generated card header.
// Provisional (unread 37bcc57cb1c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Launch the Fleet
static SOLDIER: CardDef = Token::SoldierTokenW11CreatureSoldier.card();

pub static CARD: CardDef = Printed::LaunchTheFleet
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &SOLDIER,
        1,
        each_opponent(),
    ))])
    .card()
    .creating(&[&SOLDIER]);
