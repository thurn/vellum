// Generated from the card store by `just card header`: notes go below the end marker.
//! Eutropia the Twice-Favored {1}{G}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on target
//! creature. That creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 2fd26578a62f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EutropiaTheTwiceFavored
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
