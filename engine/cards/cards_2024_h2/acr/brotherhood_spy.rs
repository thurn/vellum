// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Spy {1}{U}
//! Creature — Human Assassin, 1/3
//!
//! At the beginning of combat on your turn, if you control a legendary Assassin, this creature gets
//! +1/+0 until end of turn and can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 2458cd2c5db0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodSpy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Assassin),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
