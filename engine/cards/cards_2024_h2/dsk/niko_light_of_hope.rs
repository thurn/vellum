// Generated from the card store by `just card header`: notes go below the end marker.
//! Niko, Light of Hope {2}{W}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! When Niko enters, create two Shard tokens. (They're enchantments with "{2}, Sacrifice this
//! token: Scry 1, then draw a card.")
//! {2}, {T}: Exile target nonlegendary creature you control. Shards you control become copies of it
//! until the next end step. Return it to the battlefield under its owner's control at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SHARD: CardDef = Token::ShardToken
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::This(CostAction::Sacrifice)],
    ))
    .effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))])
    .card();

const YOUR_SHARDS: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Shard), yours()]));

/// The delayed ability is ability 2. It is created before the Shards become copies, while "those"
/// is still the exiled creature, which no player can tell from the printed order. The copies end
/// as the next end step begins, before that ability returns the creature.
pub static CARD: CardDef = Printed::NikoLightOfHope
    .abilities(&[
        when_enters(&create_tokens(you(), &SHARD, 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                creature(),
                yours(),
            ])))
            .effect(&sequence(&[
                exile(target()),
                delay_with(2, those()),
                become_copy(YOUR_SHARDS, target(), Duration::UntilNextEndStep),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card()
    .creating(&[&SHARD]);
