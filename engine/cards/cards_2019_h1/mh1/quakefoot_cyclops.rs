// Generated from the card store by `just card header`: notes go below the end marker.
//! Quakefoot Cyclops {4}{R}
//! Creature — Cyclops, 4/4
//!
//! When this creature enters, up to two target creatures can't block this turn.
//! Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
//! When you cycle this card, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 79624582e93c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuakefootCyclops
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{1}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
