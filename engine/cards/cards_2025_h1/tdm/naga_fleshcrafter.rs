// Generated from the card store by `just card header`: notes go below the end marker.
//! Naga Fleshcrafter {3}{U}
//! Creature — Snake Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield.
//! Renew — {2}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target nonlegendary
//! creature you control. Each other creature you control becomes a copy of that creature until end
//! of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature you control": every one but the creature targeted, the Naga
/// included unless it is the target.
const OTHER_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::NagaFleshcrafter
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(&creature(), None)),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            yours(),
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        ])))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            become_copy(OTHER_CREATURES, target(), Duration::EndOfTurn),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .card();
