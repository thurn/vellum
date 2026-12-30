// Generated from the card store by `just card header`: notes go below the end marker.
//! Rilsa Rael, Kingpin {3}{U}{B}
//! Legendary Creature — Human Rogue, 2/5
//!
//! Deathtouch
//! When Rilsa Rael enters, you take the initiative.
//! Whenever you attack, target attacking creature gains deathtouch until end of turn. If you've
//! completed a dungeon, that creature also gets +5/+0 and gains first strike and menace until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RilsaRaelKingpin
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::CompletedDungeon(Players::You),
                    &modify(
                        target(),
                        &[
                            Modification::ModifyPt(5, 0),
                            Modification::AddKeywords(
                                Keywords::FIRST_STRIKE.union(Keywords::MENACE),
                            ),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
