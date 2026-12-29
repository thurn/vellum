// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearthhull, the Worldseed {1}{B}{R}{G}
//! Legendary Artifact — Spacecraft, 6/7
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 2+ | {1}, {T}, Sacrifice a land: Draw two cards. You may play an additional land this turn.
//! 8+ | Flying, vigilance, haste
//! Whenever you sacrifice a land, each opponent loses 2 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HearthhullTheWorldseed
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<2>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(7)),
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::HASTE),
            ),
        ])),
        Ability::triggered(&Trigger::sacrifices(
            Players::You,
            vellum_card::Subject::A(Filter::Types(Types::LAND)),
        ))
        .effect(&lose_life(each_opponent(), 2)),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::LAND)),
        ],
    ))
    .effect(&sequence(&[
        draw(you(), 2),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

