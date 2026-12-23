// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Ham, Peter Porker {1}{G}
//! Legendary Creature — Spider Boar Hero, 2/2
//!
//! When Spider-Ham enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Animal May-Ham — Other Spiders, Boars, Bats, Bears, Birds, Cats, Dogs, Frogs, Jackals, Lizards,
//! Mice, Otters, Rabbits, Raccoons, Rats, Squirrels, Turtles, and Wolves you control get +1/+1.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

const ANIMALS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Spider),
    Filter::Subtype(Subtype::Boar),
    Filter::Subtype(Subtype::Bat),
    Filter::Subtype(Subtype::Bear),
    Filter::Subtype(Subtype::Bird),
    Filter::Subtype(Subtype::Cat),
    Filter::Subtype(Subtype::Dog),
    Filter::Subtype(Subtype::Frog),
    Filter::Subtype(Subtype::Jackal),
    Filter::Subtype(Subtype::Lizard),
    Filter::Subtype(Subtype::Mouse),
    Filter::Subtype(Subtype::Otter),
    Filter::Subtype(Subtype::Rabbit),
    Filter::Subtype(Subtype::Raccoon),
    Filter::Subtype(Subtype::Rat),
    Filter::Subtype(Subtype::Squirrel),
    Filter::Subtype(Subtype::Turtle),
    Filter::Subtype(Subtype::Wolf),
]);
pub static CARD: CardDef = Printed::SpiderHamPeterPorker
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[ANIMALS, yours()]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Animal May-Ham")])
    .card()
    .creating(&[&FOOD]);
