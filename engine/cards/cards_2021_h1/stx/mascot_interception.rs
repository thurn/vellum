// Generated from the card store by `just card header`: notes go below the end marker.
//! Mascot Interception {3}{R}
//! Sorcery
//!
//! This spell costs {3} less to cast if it targets a creature token.
//! Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread 665565293d76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MascotInterception
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Token]),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
