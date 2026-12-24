// Generated from the card store by `just card header`: notes go below the end marker.
//! Depower {2}{U}
//! Instant
//!
//! This spell costs {2} less to cast if it targets an attacking creature.
//! Target creature gets -4/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread ffca7eba023d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Depower
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(-4, 0)],
                    Duration::EndOfTurn,
                ),
                draw(you(), 1),
            ])),
    ])
    .card();
