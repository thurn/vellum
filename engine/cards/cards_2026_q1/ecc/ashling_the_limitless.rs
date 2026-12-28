// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling, the Limitless {2}{R}
//! Legendary Creature — Elemental Sorcerer, 2/3
//!
//! Elemental permanent spells you cast from your hand gain evoke {4} as you cast them. (If you cast
//! a spell for its evoke cost, it's sacrificed when it enters.)
//! Whenever you sacrifice a nontoken Elemental, create a token that's a copy of it. The token gains
//! haste until end of turn. At the beginning of your next end step, sacrifice it unless you pay
//! {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELEMENTAL: Filter = Filter::Subtype(Subtype::Elemental);

const ELEMENTAL_PERMANENT_SPELLS: Filter =
    Filter::All(&[ELEMENTAL, Filter::Types(Types::PERMANENT)]);

const NONTOKEN_ELEMENTAL: Filter = Filter::All(&[nontoken(), ELEMENTAL]);

static YOU_SACRIFICE_AN_ELEMENTAL: Trigger =
    Trigger::sacrifices(Players::You, vellum_card::Subject::A(NONTOKEN_ELEMENTAL));

static EVOKE: [Ability; 1] = [Ability::evoke()];

pub static CARD: CardDef = Printed::AshlingTheLimitless
    .abilities(&[
        Ability::rule_change(&RuleChange::spells_gain_evoke(
            ELEMENTAL_PERMANENT_SPELLS,
            Zone::Hand,
            mana("{4}"),
        )),
        Ability::triggered(&YOU_SACRIFICE_AN_ELEMENTAL).effect(&sequence(&[
            create_copy(you(), Objects::TriggeredOn),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(2, those()),
        ])),
        // "At the beginning of your next end step, sacrifice it unless you pay {W}{U}{B}{R}{G}."
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next()).effect(
            &unless_pays(
                &sacrifice(carried_objects_you_control()),
                you(),
                mana("{W}{U}{B}{R}{G}"),
            ),
        ),
    ])
    .grants(&EVOKE)
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::The(ReferenceNoun::Token)),
        (2, Reference::It),
    ])])
    .card();
