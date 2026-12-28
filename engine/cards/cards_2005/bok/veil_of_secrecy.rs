// Generated from the card store by `just card header`: notes go below the end marker.
//! Veil of Secrecy {1}{U}
//! Instant — Arcane
//!
//! Target creature gains shroud until end of turn and can't be blocked this turn. (A creature with
//! shroud can't be the target of spells or abilities.)
//! Splice onto Arcane—Return a blue creature you control to its owner's hand. (As you cast an
//! Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add
//! this card's effects to that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::VeilOfSecrecy
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::SHROUD)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::splice_onto_cost(
            &ARCANE,
            Cost::of_parts(&[CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLUE),
            ]))]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
