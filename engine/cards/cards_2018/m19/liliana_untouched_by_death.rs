// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Untouched by Death {2}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 4
//!
//! +1: Mill three cards. If at least one Zombie card is milled this way, each opponent loses 2 life
//! and you gain 2 life.
//! −2: Target creature gets -X/-X until end of turn, where X is the number of Zombies you control.
//! −3: You may cast Zombie spells from your graveyard this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::LilianaUntouchedByDeath
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            mill(you(), 3),
            if_then(
                Condition::Compare(
                    Amount::Count(&matching(&Objects::Those, Filter::Subtype(Subtype::Zombie))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(&ZOMBIES, &ZOMBIES)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-3)).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CastFromGraveyard {
                    spells: Filter::Subtype(Subtype::Zombie),
                    parts: &[],
                    enters_with: None,
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
