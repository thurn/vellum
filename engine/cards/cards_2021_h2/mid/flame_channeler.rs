// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Channeler {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! When a spell you control deals damage, transform this creature.
//!
//! Embodiment of Flame
//! Creature — Elemental Wizard, 3/3
//!
//! Whenever a spell you control deals damage, put a flame counter on this creature.
//! {1}, Remove a flame counter from this creature: Exile the top card of your library. You may play
//! that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

/// "A spell you control deals damage": a spell is an object on the stack.
const SPELL_DAMAGE: Trigger = Trigger::deals_in_all(
    Subject::A(Filter::All(&[Filter::InZone(Zone::Stack), yours()])),
    Dealing::Any,
);

pub static CARD: CardDef = card_with_shape(
    Card::FlameChanneler,
    PrintedShape::FlameChanneler,
    &[
        Printed::FlameChanneler
            .abilities(&[Ability::triggered(&SPELL_DAMAGE).effect(&transform(this()))]),
        Printed::EmbodimentOfFlame
            .abilities(&[
                Ability::triggered(&SPELL_DAMAGE).effect(&add_counters(
                    this(),
                    CounterKind::Flame,
                    1,
                )),
                Ability::activated(Cost::of(
                    mana("{1}"),
                    &[CostPart::remove(CounterKind::Flame)],
                ))
                .effect(&sequence(&[
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ])),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])]),
    ],
);
