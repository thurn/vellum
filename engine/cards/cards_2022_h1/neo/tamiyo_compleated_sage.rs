// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo, Compleated Sage {2}{G}{G/U/P}{U}
//! Legendary Planeswalker — Tamiyo, loyalty 5
//!
//! Compleated ({G/U/P} can be paid with {G}, {U}, or 2 life. If life was paid, this planeswalker
//! enters with two fewer loyalty counters.)
//! +1: Tap up to one target artifact or creature. It doesn't untap during its controller's next
//! untap step.
//! −X: Exile target nonland permanent card with mana value X from your graveyard. Create a token
//! that's a copy of that card.
//! −7: Create Tamiyo's Notebook, a legendary colorless Book artifact token with "Spells you cast
//! cost {2} less to cast" and "{T}: Draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static NOTEBOOK: CardDef = Token::TamiyosNotebook
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        )),
        Ability::activated(Cost::TAP).effect(&draw(you(), 1)),
    ])
    .card();

pub static CARD: CardDef = Printed::TamiyoCompleatedSage
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), creature()]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&land()),
                    yours(),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&sequence(&[exile(target()), create_copy(you(), those())])),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &NOTEBOOK, 1)),
    ])
    .wordings(&[
        Wording::of(1)
            .joined(&[Join::Stop])
            .refers(&[(0, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))]),
    ])
    .card()
    .creating(&[&NOTEBOOK]);
