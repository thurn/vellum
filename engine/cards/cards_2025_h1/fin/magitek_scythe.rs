// Generated from the card store by `just card header`: notes go below the end marker.
//! Magitek Scythe {4}
//! Artifact — Equipment
//!
//! A Test of Your Reflexes! — When this Equipment enters, you may attach it to target creature you
//! control. If you do, that creature gains first strike until end of turn and must be blocked this
//! turn if able.
//! Equipped creature gets +2/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBeBlocked(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MagitekScythe
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &attach(this(), target())),
            if_then(
                Condition::Did,
                &sequence(&[
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                    change_rule(&MUST_BE_BLOCKED, Duration::EndOfTurn),
                ]),
            ),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[FlavorWord::new(0, "A Test of Your Reflexes!")])
    .card();
