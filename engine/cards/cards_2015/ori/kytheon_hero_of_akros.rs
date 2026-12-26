// Generated from the card store by `just card header`: notes go below the end marker.
//! Kytheon, Hero of Akros {W}
//! Legendary Creature — Human Soldier, 2/1
//!
//! At end of combat, if Kytheon and at least two other creatures attacked this combat, exile
//! Kytheon, then return him to the battlefield transformed under his owner's control.
//! {2}{W}: Kytheon gains indestructible until end of turn.
//!
//! Gideon, Battle-Forged
//! Legendary Planeswalker — Gideon, loyalty 3
//!
//! +2: Up to one target creature an opponent controls attacks Gideon during its controller's next
//! turn if able.
//! +1: Until your next turn, target creature gains indestructible. Untap that creature.
//! 0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's
//! still a planeswalker. Prevent all damage that would be dealt to him this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_GIDEON: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttacksPermanentIfAble(target(), this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = card_with_shape(
    Card::KytheonHeroOfAkros,
    PrintedShape::KytheonHeroOfAkros,
    &[
        Printed::KytheonHeroOfAkros.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer))
                .only_if(&Condition::AttackedAlongside(this(), 2))
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
            Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        ]),
        Printed::GideonBattleForged.abilities(&[
            Ability::loyalty(2)
                .target(
                    &TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ]))
                    .optional(),
                )
                .effect(&change_rule(&ATTACKS_GIDEON, Duration::DuringTheirNextTurn)),
            Ability::loyalty(1)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::UntilYourNextTurn,
                    ),
                    Effect::Untap(target()),
                ])),
            Ability::loyalty(0).effect(&sequence(&[
                modify(
                    this(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Human),
                        Modification::AddSubtype(Subtype::Soldier),
                    ],
                    Duration::EndOfTurn,
                ),
                prevent_damage(
                    Recipients::Permanents(this()),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    false,
                ),
            ])),
        ]),
    ],
);
