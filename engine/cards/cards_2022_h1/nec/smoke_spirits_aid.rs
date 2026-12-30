// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoke Spirits' Aid {X}{R}
//! Sorcery
//!
//! For each of up to X target creatures, create a red Aura enchantment token named Smoke Blessing
//! attached to that creature. Those tokens have enchant creature and "When enchanted creature dies,
//! it deals 1 damage to its controller and you create a Treasure token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static BLESSING: CardDef = Token::SmokeBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(controller_of(that_card())),
                amount: Amount::Fixed(1),
            },
            create_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);

pub static CARD: CardDef = Printed::SmokeSpiritsAid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::CreateAttached {
            player: Players::You,
            token: &BLESSING,
            to: target(),
        }))])
    .card()
    .creating(&[&BLESSING, &TREASURE]);
