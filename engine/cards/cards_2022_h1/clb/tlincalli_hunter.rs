// Generated from the card store by `just card header`: notes go below the end marker.
//! Tlincalli Hunter {5}{G}{G}
//! Creature — Scorpion Scout, 7/7
//!
//! Trample
//! Once each turn, you may pay {0} rather than pay the mana cost for a creature spell you cast from
//! exile.
//!
//! Retrieve Prey {1}{G}
//! Sorcery — Adventure
//!
//! Exile target creature card from your graveyard. Until the end of your next turn, you may cast
//! that card. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TlincalliHunter,
    PrintedShape::TlincalliHunter,
    &[
        Printed::TlincalliHunter
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::rule_change(
                &RuleChange::pay_instead_once_each_turn(creature(), Zone::Exile, mana("{0}")),
            )]),
        Printed::RetrievePrey.abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                exile(target()),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN,
                ),
            ]))]),
    ],
);
