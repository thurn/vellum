// Generated from the card store by `just card header`: notes go below the end marker.
//! Return Upon the Tide {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. If it's an Elf, create two
//! 1/1 green Elf Warrior creature tokens.
//! Foretell {3}{B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Return Upon the Tide
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ReturnUponTheTide
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                if_then(
                    Condition::Is(those(), Filter::Subtype(Subtype::Elf)),
                    &create_tokens(you(), &ELF_WARRIOR, 2),
                ),
            ])),
        Ability::foretell(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Foretell(mana("{3}{B}"))])
    .card()
    .creating(&[&ELF_WARRIOR]);
