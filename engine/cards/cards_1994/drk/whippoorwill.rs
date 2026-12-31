// Generated from the card store by `just card header`: notes go below the end marker.
//! Whippoorwill {G}
//! Creature — Bird, 1/1
//!
//! {G}{G}, {T}: Target creature can't be regenerated this turn. Damage that would be dealt to that
//! creature this turn can't be prevented or dealt instead to another permanent or player. When the
//! creature dies this turn, exile the creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whippoorwill
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Regenerate(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::PreventOrRedirectDamageTo(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&exile(Objects::TriggeredOnIn(Zone::Graveyard))),
    ])
    .card();
