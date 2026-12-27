// Generated from the card store by `just card header`: notes go below the end marker.
//! Geth, Lord of the Vault {4}{B}{B}
//! Legendary Creature — Phyrexian Zombie, 5/5
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! {X}{B}: Put target artifact or creature card with mana value X from an opponent's graveyard onto
//! the battlefield tapped under your control. Then that player mills X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GethLordOfTheVault
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{B}")))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            Filter::Whose(&Players::EachOpponent),
            Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
        ])))
        .effect(&sequence(&[
            put_onto_battlefield(
                &const {
                    PutOnto {
                        tapped: true,
                        ..onto_battlefield_under(target(), you())
                    }
                },
            ),
            Effect::Mill {
                player: Players::OwnerOf(target()),
                count: Amount::X,
            },
        ]))])
    .card();
