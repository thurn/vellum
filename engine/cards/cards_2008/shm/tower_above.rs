// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Above {2/G}{2/G}{2/G}
//! Sorcery
//!
//! ({2/G} can be paid with any two mana or with {G}. This card's mana value is 6.)
//! Until end of turn, target creature gets +4/+4 and gains trample, wither, and "When this creature
//! attacks, target creature blocks it this turn if able." (It deals damage to creatures in the form
//! of -1/-1 counters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerAbove
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::WITHER)),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
