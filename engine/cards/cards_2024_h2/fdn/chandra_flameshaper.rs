// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Flameshaper {5}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 6
//!
//! +2: Add {R}{R}{R}. Exile the top three cards of your library. Choose one. You may play that card
//! this turn.
//! +1: Create a token that's a copy of target creature you control, except it has haste and "At the
//! beginning of the end step, sacrifice this token."
//! −4: Chandra deals 8 damage divided as you choose among any number of target creatures and/or
//! planeswalkers.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraFlameshaper
    .abilities(&[
        Ability::loyalty(2).effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)),
            exile(top_of_library(&Players::You, 3)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::loyalty(1)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
        Ability::loyalty(-4)
            .target(
                &TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))
                .range(0, 8),
            )
            .effect(&deal_divided(8)),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();
