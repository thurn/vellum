// Generated from the card store by `just card header`: notes go below the end marker.
//! Glamdring, Foe-hammer {2}
//! Legendary Artifact — Equipment
//!
//! Instant and sorcery spells you cast cost {X} less to cast, where X is equipped creature's power.
//! Equip {2}
//!
//! Gleam of Death {3}{U}
//! Sorcery — Adventure
//!
//! Mill six cards, then put all instant and sorcery cards from among them into your hand. (Then
//! exile this card. You may cast the artifact later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GlamdringFoeHammer,
    PrintedShape::GlamdringFoeHammer,
    &[
        Printed::GlamdringFoeHammer.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                SpellCost::LessBy(&Amount::Power(Objects::AttachedTo)),
            )),
            Ability::equip(mana("{2}")),
        ]),
        Printed::GleamOfDeath.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 6),
            return_to_hand(Objects::Matching(
                &those(),
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
        ]))]),
    ],
);
