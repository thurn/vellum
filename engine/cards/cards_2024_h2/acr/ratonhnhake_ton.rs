// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratonhnhaké꞉ton {W}{U}{B}
//! Legendary Creature — Human Assassin, 3/3
//!
//! As long as Ratonhnhaké꞉ton hasn't dealt damage yet, it has hexproof and can't be blocked.
//! Whenever Ratonhnhaké꞉ton deals combat damage to a player, create a 1/1 black Assassin creature
//! token with menace. When you do, return target Equipment card from your graveyard to the
//! battlefield, then attach it to that token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ASSASSIN: CardDef = Token::AssassinToken.keywords(Keywords::MENACE).card();

const NO_DAMAGE_YET: Condition =
    Condition::Not(&Condition::Is(Objects::This, Filter::HasDealtDamage));

pub static CARD: CardDef = Printed::RatonhnhakeTon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(NO_DAMAGE_YET),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&NO_DAMAGE_YET)
        .in_paragraph_before(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            create_tokens(you(), &ASSASSIN, 1),
            reflexive_carrying_objects(Condition::Did, 3, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                yours(),
            ])))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                attach(those(), Objects::Carried),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(2, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&ASSASSIN]);
