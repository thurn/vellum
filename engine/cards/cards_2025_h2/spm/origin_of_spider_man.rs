// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Spider-Man {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 2/1 green Spider creature token with reach.
//! II — Put a +1/+1 counter on target creature you control. It becomes a legendary Spider Hero in
//! addition to its other types.
//! III — Target creature you control gains double strike until end of turn.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();
pub static CARD: CardDef = Printed::OriginOfSpiderMan
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &SPIDER, 1)),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[
                        Modification::AddSupertypes(Supertypes::LEGENDARY),
                        Modification::AddSubtype(Subtype::Spider),
                        Modification::AddSubtype(Subtype::Hero),
                    ],
                    Duration::Indefinite,
                ),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&SPIDER]);
