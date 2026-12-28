// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimehorn Aurochs {4}{G}
//! Snow Creature — Aurochs, 3/3
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking
//! Aurochs.
//! {2}{S}: Target creature blocks target creature this turn if able. ({S} can be paid with one mana
//! from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimehornAurochs
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aurochs),
                    Filter::Attacking,
                ])))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}{S}")))
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: nth_target(1),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
