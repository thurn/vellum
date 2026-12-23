// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Intervention {2}{B}
//! Sorcery
//!
//! Void — This spell costs {2} less to cast if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn.
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalIntervention
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::VOID),
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
    ])
    .card();
