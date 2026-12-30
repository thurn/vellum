// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle en-Vec {1}{W}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Target opponent chooses any number of creatures they control. During that player's next
//! turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of
//! that turn's end step, destroy each of the chosen creatures that didn't attack this turn.
//! Activate only during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures": all but the ones that the player just chose.
const OTHER_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Not(&Filter::OneOf(&those())),
]));

pub static CARD: CardDef = Printed::OracleEnVec
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_any_number(
                    target_player(),
                    permanents_controlled_by(&target_player(), creature()),
                    Prompt::new(Purpose::Choose),
                ),
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::MustAttack(those()),
                        when: When::AsUsual,
                    },
                    Duration::DuringTheirNextTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::Attack(OTHER_CREATURES),
                        when: When::Never,
                    },
                    Duration::DuringTheirNextTurn,
                ),
                delay_in_their_next_turn(1, target_player()),
            ])),
        Ability::triggered(&Trigger::during_their_next_turn(TurnStep::End)).effect(&destroy(
            matching(&carried_object(), Filter::Not(&Filter::AttackedThisTurn)),
        )),
    ])
    .card();
