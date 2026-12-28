// Generated from the card store by `just card header`: notes go below the end marker.
//! Deekah, Fractal Theorist {4}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 0/0 green and blue
//! Fractal creature token. Put X +1/+1 counters on it, where X is that spell's mana value.
//! {3}{U}: Target creature token can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deekah, Fractal Theorist
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::DeekahFractalTheorist
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &FRACTAL, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::ManaValue(Objects::TriggeredOn),
                },
            ])),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Token]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FRACTAL]);
