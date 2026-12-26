// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascent of the Worthy {1}{W}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Choose a creature you control. Until your next turn, all damage that would be dealt to
//! creatures you control is dealt to that creature instead.
//! III — Return target creature card from your graveyard to the battlefield with a flying counter
//! on it. That creature is an Angel Warrior in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static TO_YOUR_CREATURES: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(permanents(Filter::All(&[
        creature(),
        yours(),
    ])))),
    combat: None,
};

pub static CARD: CardDef = Printed::AscentOfTheWorthy
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[
            choose(
                you(),
                permanents(Filter::All(&[creature(), yours()])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::ReplaceDamage {
                matching: &TO_YOUR_CREATURES,
                rewrite: Rewrite::DealtTo(those()),
                duration: Duration::UntilYourNextTurn,
            },
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::Flying, Amount::Fixed(1))],
                changed: &[
                    Modification::AddSubtype(Subtype::Angel),
                    Modification::AddSubtype(Subtype::Warrior),
                ],
                ..onto_battlefield(target())
            })),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
