// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuma, Proud Protector {5}{R}{G}{W}
//! Legendary Creature — Human Ranger, 6/6
//!
//! This spell costs {1} less to cast for each land card in your graveyard.
//! Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card.
//! Whenever a Desert card is put into your graveyard from anywhere, create a 4/2 green Plant
//! Warrior creature token with reach.
// End of the generated card header.
// Provisional (unread f68749c0a14f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Yuma, Proud Protector
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
        if_then(Condition::Did, &draw(you(), 1)),
    ]),
);
static PLANT_WARRIOR: CardDef = Token::PlantWarriorToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::YumaProudProtector
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            ))),
        ))
        .on_the_stack(),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Desert)),
                )
                .whose(Players::You)
            },
        )
        .effect(&create_tokens(you(), &PLANT_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&PLANT_WARRIOR]);
