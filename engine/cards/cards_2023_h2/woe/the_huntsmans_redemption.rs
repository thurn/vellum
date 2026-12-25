// Generated from the card store by `just card header`: notes go below the end marker.
//! The Huntsman's Redemption {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 3/3 green Beast creature token.
//! II — You may sacrifice a creature. If you do, search your library for a creature or basic land
//! card, reveal it, put it into your hand, then shuffle.
//! III — Up to two target creatures each get +2/+2 and gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Huntsman's Redemption
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::TheHuntsmansRedemption
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::chapter(2).effect(&sequence(&[
            may(you(), &sacrifice_chosen(you(), creature(), 1)),
            if_then(
                Condition::Did,
                &search(
                    you(),
                    Filter::AnyOf(&[
                        creature(),
                        Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                    ]),
                    Found::RevealToHand,
                ),
            ),
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&BEAST]);
