// Generated from the card store by `just card header`: notes go below the end marker.
//! Temmet, Vizier of Naktamun {W}{U}
//! Legendary Creature — Human Cleric, 2/2
//!
//! At the beginning of combat on your turn, target creature token you control gets +1/+1 until end
//! of turn and can't be blocked this turn.
//! Embalm {3}{W}{U} ({3}{W}{U}, Exile this card from your graveyard: Create a token that's a copy
//! of it, except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread 6ab3409a1352, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemmetVizierOfNaktamun
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::embalm(mana("{3}{W}{U}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
