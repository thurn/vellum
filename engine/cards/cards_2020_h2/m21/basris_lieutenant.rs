// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Lieutenant {3}{W}
//! Creature — Human Knight, 3/4
//!
//! Vigilance, protection from multicolored
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! Whenever this creature or another creature you control dies, if it had a +1/+1 counter on it,
//! create a 2/2 white Knight creature token with vigilance.
// End of the generated card header.
// Provisional (unread ac61599adb14, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Basri's Lieutenant
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::BasrisLieutenant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::PlusOne),
            ))
            .effect(&create_tokens(you(), &KNIGHT, 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&KNIGHT]);
