// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Fells the Godsire {3}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile target creature an opponent controls with power 3 or greater.
//! II — Create a 2/1 white Cat Warrior creature token, then put a vigilance counter on a creature
//! you control.
//! III — Target creature you control gains double strike until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAT_WARRIOR: CardDef = Token::CatWarriorToken.card();

pub static CARD: CardDef = Printed::AjaniFellsTheGodsire
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                    power_at_least(3),
                ]),
            ))
            .effect(&exile(target())),
        Ability::chapter(2)
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[
                create_tokens(you(), &CAT_WARRIOR, 1),
                sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Battlefield, &you(), creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    add_counters(those(), CounterKind::Vigilance, 1),
                ]),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&CAT_WARRIOR]);
