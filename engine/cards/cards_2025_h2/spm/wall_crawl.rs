// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall Crawl {3}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 2/1 green Spider creature token with reach, then you gain
//! 1 life for each Spider you control.
//! Spiders you control get +1/+1 and can't be blocked by creatures with defender.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();
const SPIDERS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Spider), yours()]));
pub static CARD: CardDef = Printed::WallCrawl
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &SPIDER, 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: SPIDERS_YOU_CONTROL,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&blocked_by(
            SPIDERS_YOU_CONTROL,
            BlockedBy::Matching(&Filter::Keywords(Keywords::DEFENDER)),
        ))
        .in_paragraph_before(),
    ])
    .card()
    .creating(&[&SPIDER]);
