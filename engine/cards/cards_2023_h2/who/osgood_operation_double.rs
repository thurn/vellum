// Generated from the card store by `just card header`: notes go below the end marker.
//! Osgood, Operation Double {2}{U}{U}
//! Legendary Creature — Human Alien Shapeshifter, 2/2
//!
//! When you cast this spell, create a token that's a copy of it, except it isn't legendary.
//! {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an
//! artifact.
//! Paradox — Whenever you cast a spell from anywhere other than your hand, investigate. (Create a
//! Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::OsgoodOperationDouble
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&create_copy_except(you(), this(), ExceptIx::new(0))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .effect(&investigate()),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Paradox")])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card()
    .creating(&[&crate::tokens::CLUE]);
