// Generated from the card store by `just card header`: notes go below the end marker.
//! Gogo, Mysterious Mime {3}{R}
//! Legendary Creature — Wizard, 2/2
//!
//! At the beginning of combat on your turn, you may have Gogo become a copy of another target
//! creature you control until end of turn, except its name is Gogo, Mysterious Mime. If you do,
//! Gogo and that creature each get +2/+0 and gain haste until end of turn and attack this turn if
//! able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOGO_AND_TARGET: Objects = Objects::And(&this(), &target());

pub static CARD: CardDef = Printed::GogoMysteriousMime
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                    .other(),
            )
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::BecomeCopy {
                        objects: this(),
                        of: target(),
                        except: Some(ExceptIx::new(0)),
                        duration: Duration::EndOfTurn,
                    },
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        modify(
                            GOGO_AND_TARGET,
                            &[
                                Modification::ModifyPt(2, 0),
                                Modification::AddKeywords(Keywords::HASTE),
                            ],
                            Duration::EndOfTurn,
                        ),
                        change_rule(
                            &RuleChange {
                                players: Players::You,
                                what: Governed::MustAttack(those()),
                                when: When::AsUsual,
                            },
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ])),
    ])
    .excepts(&[CopyException(&[CopyChange::Name("Gogo, Mysterious Mime")])])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::Name), (1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
