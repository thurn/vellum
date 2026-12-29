// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldbug, Humanity's Ally {1}{W}{U}
//! Legendary Artifact Creature — Robot, 3/3
//!
//! More Than Meets the Eye {W}{U} (You may cast this card converted for {W}{U}.)
//! Prevent all combat damage that would be dealt to attacking Humans you control.
//! Whenever you cast your second spell each turn, convert Goldbug.
//!
//! Goldbug, Scrappy Scout
//! Legendary Artifact — Vehicle, 1/3
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Human spells you control can't be countered.
//! Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, Replaced, Subject};

static HUMAN: Filter = Filter::Subtype(Subtype::Human);
/// "Convert Goldbug."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{W}{U}"))];

pub static CARD: CardDef = card_with_shape(
    Card::GoldbugHumanitysAlly,
    PrintedShape::GoldbugHumanitysAlly,
    &[
        Printed::GoldbugHumanitysAlly
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::replacing(&Replacement {
                    replaces: Replaced::Damage(&DamageMatch {
                        source: Filter::Any,
                        to: Some(Recipients::Permanents(permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Human),
                            Filter::Whose(&Players::You),
                            Filter::Attacking,
                        ])))),
                        combat: Some(true),
                    }),
                    rewrite: Rewrite::PreventAll,
                }),
                Ability::triggered(
                    &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
                )
                .effect(&CONVERT),
            ]),
        Printed::GoldbugScrappyScout
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::living_metal(),
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::Counter(Objects::All {
                        zone: Zone::Stack,
                        filter: Filter::Subtype(Subtype::Human),
                    }),
                    when: When::Never,
                }),
                Ability::triggered(&Trigger::attacks_with_at_least(
                    Subject::This,
                    1,
                    &HUMAN,
                    Players::You,
                ))
                .effect(&sequence(&[draw(you(), 1), CONVERT])),
            ])
            .wordings(&[Wording::of(2).joined(&[Join::And])]),
    ],
);
