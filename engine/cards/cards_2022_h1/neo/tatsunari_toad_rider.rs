// Generated from the card store by `just card header`: notes go below the end marker.
//! Tatsunari, Toad Rider {2}{B}
//! Legendary Creature — Human Ninja, 3/3
//!
//! Whenever you cast an enchantment spell, if you don't control a creature named Keimi, create
//! Keimi, a legendary 3/3 black and green Frog creature token with "Whenever you cast an
//! enchantment spell, each opponent loses 1 life and you gain 1 life."
//! {1}{G/U}: Tatsunari and target Frog you control can't be blocked this turn except by creatures
//! with flying or reach.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tatsunari, Toad Rider
static KEIMI: CardDef = Token::Keimi
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();

const A_KEIMI: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Named("Keimi"),
    yours(),
]));

const FLYING_OR_REACH: Filter = Filter::AnyOf(&[
    Filter::Keywords(Keywords::FLYING),
    Filter::Keywords(Keywords::REACH),
]);

pub static CARD: CardDef = Printed::TatsunariToadRider
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .only_if(&Condition::Not(&exists(&A_KEIMI)))
        .effect(&create_tokens(you(), &KEIMI, 1)),
        Ability::activated(Cost::mana(mana("{1}{G/U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Frog), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                change_rule(
                    &blocked_by(this(), BlockedBy::OnlyMatching(&FLYING_OR_REACH)),
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &blocked_by(target(), BlockedBy::OnlyMatching(&FLYING_OR_REACH)),
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&KEIMI]);
