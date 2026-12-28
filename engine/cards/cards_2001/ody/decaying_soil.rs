// Generated from the card store by `just card header`: notes go below the end marker.
//! Decaying Soil {1}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, exile a card from your graveyard.
//! Threshold — As long as there are seven or more cards in your graveyard, this enchantment has
//! "Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {1}.
//! If you do, return that card to your hand."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::DecayingSoil
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .grants(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &return_to_hand(that_card())),
    ]))])
    .card();
