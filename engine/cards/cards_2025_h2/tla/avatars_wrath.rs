// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar's Wrath {2}{W}{W}
//! Sorcery
//!
//! Choose up to one target creature, then airbend all other creatures. (Exile them. While each one
//! is exiled, its owner may cast it for {2} rather than its mana cost.)
//! Until your next turn, your opponents can't cast spells from anywhere other than their hands.
//! Exile Avatar's Wrath.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarsWrath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            choose(you(), target(), Prompt::new(Purpose::Choose).most(1)),
            airbend(except_those(&permanents(creature()))),
            change_rule(
                &RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::CastFromZone {
                        zones: ZoneSet::GRAVEYARD
                            .union(ZoneSet::EXILE)
                            .union(ZoneSet::of(Zone::Library))
                            .union(ZoneSet::of(Zone::Command)),
                        spells: Filter::Any,
                    },
                    when: When::Never,
                },
                Duration::UntilYourNextTurn,
            ),
            exile(this()),
        ]))])
    .card();
