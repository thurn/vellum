// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Leviathan {4}{U}{U}
//! Enchantment Creature — Saga Leviathan, 6/6
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Return each creature that isn't a Kraken, Leviathan, Merfolk, Octopus, or Serpent to its
//! owner's hand.
//! II, III — Until end of turn, whenever a Kraken, Leviathan, Merfolk, Octopus, or Serpent attacks,
//! draw a card.
//! Ward {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Kraken, Leviathan, Merfolk, Octopus, or Serpent."
const SEA_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Kraken),
    Filter::Subtype(Subtype::Leviathan),
    Filter::Subtype(Subtype::Merfolk),
    Filter::Subtype(Subtype::Octopus),
    Filter::Subtype(Subtype::Serpent),
]);

pub static CARD: CardDef = Printed::SummonLeviathan
    .abilities(&[
        Ability::chapter(1).effect(&return_to_hand(permanents(Filter::All(&[
            creature(),
            Filter::Not(&SEA_CREATURE),
        ])))),
        Ability::chapters::<2, 3>().effect(&grant_trigger(3)),
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::A(SEA_CREATURE))
                .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
