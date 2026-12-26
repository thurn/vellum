// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, the Sojourner {3}{W}{U}
//! Legendary Planeswalker — Venser, loyalty 3
//!
//! +2: Exile target permanent you own. Return it to the battlefield under your control at the
//! beginning of the next end step.
//! −1: Creatures can't be blocked this turn.
//! −8: You get an emblem with "Whenever you cast a spell, exile target permanent."
// End of the generated card header.
// Provisional (unread f0144c48ebe2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
pub static EMBLEM: CardDef = card(
    "Venser, the Sojourner Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&exile(target())),
    ])],
);

pub static CARD: CardDef = Printed::VenserTheSojourner
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Owned(&Players::You),
            ))
            .effect(&sequence(&[exile(target()), delay_with(3, those())])),
        Ability::activated(Cost::loyalty(-1)).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(permanents(Filter::Types(Types::CREATURE))),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
