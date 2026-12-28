// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Echoes
//! Land
//!
//! {T}: Add {C}.
//! {5}: This land becomes a copy of target creature you control until end of turn. The "legend
//! rule" doesn't apply to permanents you control this turn.
// End of the generated card header.

use crate::prelude::*;

const LEGEND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LegendRule(permanents(yours())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::HallOfEchoes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{5}")))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                Effect::BecomeCopy {
                    objects: this(),
                    of: target(),
                    except: None,
                    duration: Duration::EndOfTurn,
                },
                change_rule(&LEGEND, Duration::EndOfTurn),
            ])),
    ])
    .card();
