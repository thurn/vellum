// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardyn, the Usurper {5}{B}{B}{B}
//! Legendary Creature — Elder Human Noble, 4/4
//!
//! Demons you control have menace, lifelink, and haste.
//! Starscourge — At the beginning of combat on your turn, exile up to one target creature card from
//! a graveyard. If you exiled a card this way, create a token that's a copy of that card, except
//! it's a 5/5 black Demon.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::ArdynTheUsurper
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Demon), yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::MENACE
                    .union(Keywords::LIFELINK)
                    .union(Keywords::HASTE),
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                creature(),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    if_you_do(),
                    &create_copy_except(you(), those(), ExceptIx::new(0)),
                ),
            ])),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(5, 5),
        CopyChange::Colors(ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Demon),
    ])])
    .flavor_words(&[FlavorWord::new(1, "Starscourge")])
    .card();
