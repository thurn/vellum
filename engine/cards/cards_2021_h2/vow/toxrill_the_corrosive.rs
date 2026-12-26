// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxrill, the Corrosive {5}{B}{B}
//! Legendary Creature — Slug Horror, 7/7
//!
//! At the beginning of each end step, put a slime counter on each creature you don't control.
//! Creatures you don't control get -1/-1 for each slime counter on them.
//! Whenever a creature you don't control with a slime counter on it dies, create a 1/1 black Slug
//! creature token.
//! {U}{B}, Sacrifice a Slug: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Toxrill, the Corrosive
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Whose(&Players::You)),
        with_counter(CounterKind::Slime),
    ])),
);
static SLUG: CardDef = Token::SlugToken.card();

pub static CARD: CardDef = Printed::ToxrillTheCorrosive
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
                CounterKind::Slime,
                1,
            ),
        ),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::Those, CounterKind::Slime),
                &Amount::Counters(Objects::Those, CounterKind::Slime),
                PtSigns::Minus,
            )],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SLUG, 1)),
        Ability::activated(Cost::of(
            mana("{U}{B}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Slug))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SLUG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each creature gets -1/-1 only for the slime counters on it")
                .at(1, P0, TurnStep::PostcombatMain)
                .battlefield(P0, &[Card::ToxrillTheCorrosive])
                .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
                .actions(&[
                    advance_to(1, TurnStep::End),
                    Resolve,
                    THEM.pt(Prop::GreenCreature, 1, 1),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    Resolve,
                    ME.has(Zone::Battlefield, "Slug Token", 1),
                ]),
        ];
}
