// Generated from the card store by `just card header`: notes go below the end marker.
//! Founding the Third Path {1}{U}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — You may cast an instant or sorcery spell with mana value 1 or 2 from your hand without
//! paying its mana cost.
//! II — Target player mills four cards.
//! III — Exile target instant or sorcery card from your graveyard. Copy it. You may cast the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANT_OR_SORCERY: Filter =
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);

pub static CARD: CardDef = Printed::FoundingTheThirdPath
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        // "Mana value 1 or 2": at least 1 and below 3, both read of the spell (see CR 601.3e).
        Ability::chapter(1).effect(&Effect::MayCast {
            player: you(),
            card: cards_in(Zone::Hand, &you(), Filter::Any),
            terms: &const {
                CastTerms::FREE
                    .spells(const { &Filter::All(&[instant_or_sorcery(), mana_value_at_least(1)]) })
            },
            free_below: Some(Amount::Fixed(3)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        }),
        Ability::chapter(2)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
        Ability::chapter(3)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                exile(target()),
                Effect::MayCast {
                    player: you(),
                    card: those(),
                    terms: &CastTerms::PLAIN,
                    free_below: None,
                    copy: true,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ])),
    ])
    .card();
