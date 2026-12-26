// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana, the Last Bloodchief {3}{B}{B}
//! Legendary Creature — Vampire Cleric, 4/4
//!
//! Flying
//! Whenever Drana attacks, defending player chooses a nonlegendary creature card in your graveyard.
//! You return that card to the battlefield with an additional +1/+1 counter on it. The creature is
//! a Vampire in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::PutOnto;

/// "A nonlegendary creature card".
const NONLEGENDARY: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
]);

pub static CARD: CardDef = Printed::DranaTheLastBloodchief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        choose(
            defending_player(),
            cards_in(Zone::Graveyard, &Players::You, NONLEGENDARY),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&PutOnto {
            counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
            changed: &[Modification::AddSubtype(Subtype::Vampire)],
            ..onto_battlefield(those())
        }),
    ]))])
    .card();
