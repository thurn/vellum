// Generated from the card store by `just card header`: notes go below the end marker.
//! Emet-Selch, Unsundered {1}{U}{B}
//! Legendary Creature — Elder Wizard, 2/4
//!
//! Vigilance
//! Whenever Emet-Selch enters or attacks, draw a card, then discard a card.
//! At the beginning of your upkeep, if there are fourteen or more cards in your graveyard, you may
//! transform Emet-Selch.
//!
//! Hades, Sorcerer of Eld
//! Legendary Creature — Avatar, 6/6
//!
//! Vigilance
//! Echo of the Lost — During your turn, you may play cards from your graveyard.
//! If a card or token would be put into your graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOT: Effect = sequence(&[draw(you(), 1), discard(you(), 1)]);

/// Echo of the Lost's two halves, the lands and the spells, during your turn.
const YOUR_TURN: Condition = Condition::TurnOf(Players::You);

pub static CARD: CardDef = card_with_shape(
    Card::EmetSelchUnsundered,
    PrintedShape::EmetSelchUnsundered,
    &[
        Printed::EmetSelchUnsundered
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                when_enters(&LOOT),
                whenever_attacks(&LOOT).in_paragraph_before(),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
                        Comparison::AtLeast,
                        Amount::Fixed(14),
                    ))
                    .effect(&may(you(), &transform(this()))),
            ]),
        Printed::HadesSorcererOfEld
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::PlayLandsFrom(Zone::Graveyard),
                    when: When::AsUsual,
                })
                .only_if(&YOUR_TURN),
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::CastFromGraveyard {
                        spells: Filter::Any,
                        parts: &[],
                        enters_with: None,
                    },
                    when: When::AsUsual,
                })
                .only_if(&YOUR_TURN)
                .in_paragraph_before(),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Owned(&Players::You),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .flavor_words(&[FlavorWord {
                ability: AbilityIx::new(0),
                word: "Echo of the Lost",
            }]),
    ],
);
