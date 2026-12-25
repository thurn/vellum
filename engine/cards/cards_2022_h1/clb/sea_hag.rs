// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Hag {4}{U}
//! Creature — Hag, 3/5
//!
//! When this creature enters, creatures your opponents control get -4/-0 until end of turn.
//!
//! Aquatic Ingress {2}{U}
//! Instant — Adventure
//!
//! Up to two target creatures each get +1/+0 until end of turn and can't be blocked this turn.
//! (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 782cd8238953, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SeaHag,
    PrintedShape::SeaHag,
    &[
        Printed::SeaHag.abilities(&[when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-4, 0)],
            Duration::EndOfTurn,
        ))]),
        Printed::AquaticIngress.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]))]),
    ],
);
