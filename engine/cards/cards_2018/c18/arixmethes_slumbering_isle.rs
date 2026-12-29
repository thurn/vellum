// Generated from the card store by `just card header`: notes go below the end marker.
//! Arixmethes, Slumbering Isle {2}{G}{U}
//! Legendary Creature — Kraken, 12/12
//!
//! Arixmethes enters tapped with five slumber counters on it.
//! As long as Arixmethes has a slumber counter on it, it's a land. (It's not a creature.)
//! Whenever you cast a spell, you may remove a slumber counter from Arixmethes.
//! {T}: Add {G}{U}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArixmethesSlumberingIsle
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Slumber,
            &Amount::Fixed(5),
        ))
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                Filter::WithCounter(Some(CounterKind::Slumber)),
            )),
            modifications: &[Modification::SetTypes(Types::LAND)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&may(
            you(),
            &remove_counters(this(), CounterKind::Slumber, 1),
        )),
        Ability::mana_of(
            Cost::TAP,
            &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
