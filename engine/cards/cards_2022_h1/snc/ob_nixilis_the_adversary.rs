// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, the Adversary {1}{B}{R}
//! Legendary Planeswalker — Nixilis, loyalty 3
//!
//! Casualty X. The copy isn't legendary and has starting loyalty X. (As you cast this spell, you
//! may sacrifice a creature with power X. When you do, copy this spell. The copy becomes a token.)
//! +1: Each opponent loses 2 life unless they discard a card. If you control a Demon or Devil, you
//! gain 2 life.
//! −2: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any
//! target."
//! −7: Target player draws seven cards and loses 7 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::ObNixilisTheAdversary
    .abilities(&[
        Ability::loyalty(1).effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &unless(
                    &lose_life(that_player(), 2),
                    that_player(),
                    Cost::of_parts(&[CostPart::discard(Filter::Any)]),
                ),
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Demon),
                            Filter::Subtype(Subtype::Devil),
                        ]),
                        yours(),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 2),
            ),
        ])),
        Ability::loyalty(-2).effect(&create_tokens(you(), &DEVIL, 1)),
        Ability::loyalty(-7)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 7),
                lose_life(target_player(), 7),
            ])),
    ])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::StartingLoyaltyOfSacrificed,
    ])])
    .casting(&[CastingOption::CasualtyX {
        except: ExceptIx::new(0),
    }])
    .card()
    .creating(&[&DEVIL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
