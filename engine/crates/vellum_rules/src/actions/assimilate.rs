//! Assimilate ([CR 701.72]).
//!
//! [CR 701.72]: https://yawgatog.com/resources/magic-rules/#R70172
//!
//! Implements: CR 701.72

use vellum_card::{CounterKind, Modification, Objects, Subtype, Types, assimilated_onto};
use vellum_kernel::memos::LinkKind;
use vellum_kernel::reference::Permanents;

use crate::card::Stop;
use crate::continuous::{control, start_on_set};
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::linked;
use crate::state::{Duration, LayerChange};
use crate::table::Capability;
use crate::zones::{self, counters};

/// [`Effect::Assimilate`](vellum_card::Effect::Assimilate): each permanent `objects` names is
/// assimilated where it is, and each card in another zone is put onto the battlefield
/// ([CR 701.72b]): "To assimilate a permanent card that's in a zone other than the battlefield, put
/// it onto the battlefield under your control with a +1/+1 counter on it. It's a Borg artifact
/// creature." An instant or sorcery card is no permanent card, so it stays where it is.
///
/// The outcome is every permanent assimilated, so "those" in the next instruction names them. In a
/// game where an ability says "assimilated with this", each remembers the source of the ability
/// that assimilated it ([CR 701.72c]): "These abilities are linked; the second refers only to
/// permanents that have been assimilated due to the first."
///
/// [CR 701.72c]: https://yawgatog.com/resources/magic-rules/#R70172c
/// [CR 701.72b]: https://yawgatog.com/resources/magic-rules/#R70172b
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let permanents = run.permanents(objects);
    let taken = if permanents.is_empty() {
        Outcome::NOTHING
    } else {
        on_battlefield(run, permanents)?
    };
    // It moves only the cards that are not on the battlefield already.
    let entered = zones::put_onto_instruction(run, &assimilated_onto(objects), None)?;
    let assimilated = taken.with(entered)?;
    if run.game().table().can(Capability::NamesAssimilated)
        && let Some(source) = run.resolution().source()
    {
        // An ability with no source, such as an emblem's, has none that names what it assimilated.
        let link = LinkKind::AssimilatedWith;
        // One it assimilated before is linked to it already.
        let new = assimilated.objects & !run.state().linked(link, source);
        linked::link(run.game(), new, source, link)?;
    }
    Ok(assimilated)
}

/// Assimilates permanents ([CR 701.72a]): "To assimilate a permanent, gain control of it and put a
/// +1/+1 counter on it. It becomes a Borg artifact creature." The three happen in that order, so
/// the counter is put on a permanent its new controller controls, which is not a creature yet if
/// it was none before. The changes last as long as it stays on the battlefield (see CR 611.2a).
///
/// The set is settled as the instruction begins, so gaining control of a permanent that `objects`
/// described as another player's does not leave it out of the rest.
///
/// [CR 701.72a]: https://yawgatog.com/resources/magic-rules/#R70172a
fn on_battlefield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
) -> Result<Outcome<L>, Stop> {
    let lasting = Duration::Indefinite;
    control::change_control(run, permanents, &[Modification::Control], (lasting, None))?;
    counters::add_one_to_each(run, permanents, CounterKind::PlusOne)?;
    let becomes = [
        LayerChange::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        LayerChange::SetSubtype(Subtype::Borg),
    ];
    let (game, resolution) = run.resolving();
    start_on_set(game, resolution, permanents, &becomes, lasting)?;
    Ok(Outcome::acted_on(run.state(), permanents.slots()))
}
