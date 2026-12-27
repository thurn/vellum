// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebellion of the Flamekin {3}{R}
//! Kindred Enchantment — Elemental
//!
//! Whenever you clash, you may pay {1}. If you do, create a 3/1 red Elemental Shaman creature
//! token. If you won, that token gains haste until end of turn. (This ability triggers after the
//! clash ends.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL_SHAMAN: CardDef = Token::ElementalShamanToken.card();

pub static CARD: CardDef = Printed::RebellionOfTheFlamekin
    .abilities(&[
        Ability::triggered(&Trigger::clashes(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &ELEMENTAL_SHAMAN, 1),
                    if_then(
                        if_you_win_the_clash(),
                        &modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&ELEMENTAL_SHAMAN]);
