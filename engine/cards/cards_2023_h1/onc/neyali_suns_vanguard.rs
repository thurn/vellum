// Generated from the card store by `just card header`: notes go below the end marker.
//! Neyali, Suns' Vanguard {2}{R}{W}
//! Legendary Creature — Human Rebel, 3/3
//!
//! Attacking tokens you control have double strike.
//! Whenever one or more tokens you control attack a player, exile the top card of your library.
//! During any turn you attacked with a token, you may play that card.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Declared;

/// "Attacking tokens you control".
const ATTACKING_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Token,
    Filter::Attacking,
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::NeyaliSunsVanguard
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: ATTACKING_TOKENS,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(Players::You, Filter::Token, Declared::ANY.at_player())
            },
        )
        .effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .played()
                    .only_if(&Condition::AttackedWith(Players::You, &Filter::Token)),
            ),
        ])),
    ])
    .card();
