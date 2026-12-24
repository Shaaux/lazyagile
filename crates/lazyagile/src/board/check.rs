//! Takes in what a check found, and settles my own changes with it.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use rules::{Item, ItemId, Sprints, StatusId};

use super::pending::{Before, ChangeId, Pending, Progress, is_saved};
use super::{OpenBoard, place};
use crate::change::{Change, Target};

/// How long a saved change stays on top if no check shows it.
const PATIENCE: Duration = Duration::from_mins(1);

/// Everything one check found. It is only used if every request was answered.
#[derive(Clone, Debug)]
pub struct Checked {
    pub started: Instant,
    pub sprints: Option<Sprints>,
    pub order: Vec<ItemId>,
    pub items: Vec<Item>,
    /// Items with a change of mine that were deleted, or hidden from me.
    pub gone: Vec<ItemId>,
}

/// What a check says about a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Arrived,
    AsBefore,
    SomethingElse,
}

impl OpenBoard {
    /// Uses what a check found. Gives back the changes it had to take back,
    /// because something else happened to their items.
    pub fn checked(&mut self, checked: Checked, now: Instant) -> Vec<Change> {
        if checked.started < self.current_since {
            return Vec::new();
        }
        self.current_since = checked.started;
        self.board.sprints = checked.sprints;
        self.order = checked.order;
        self.remove(&checked.gone.into_iter().collect());
        for item in checked.items {
            self.save(item);
        }
        let taken_back = self.settle(checked.started, now);
        self.forget_what_left();
        self.follow();
        taken_back
    }

    fn settle(&mut self, started: Instant, now: Instant) -> Vec<Change> {
        let verdicts: Vec<_> = self
            .pending
            .iter()
            .map(|pending| (pending.id, self.verdict(pending)))
            .collect();
        let mut taken_back = Vec::new();
        for (id, verdict) in verdicts {
            taken_back.extend(self.settle_one(id, verdict, started, now));
        }
        taken_back
    }

    fn settle_one(
        &mut self,
        id: ChangeId,
        verdict: Verdict,
        started: Instant,
        now: Instant,
    ) -> Vec<Change> {
        let Some(progress) = self
            .pending
            .iter()
            .find(|pending| pending.id == id)
            .map(|pending| pending.progress.clone())
        else {
            return Vec::new();
        };
        match (progress, verdict) {
            (Progress::Saved { at }, _)
                if (verdict == Verdict::Arrived && started >= at)
                    || now.duration_since(at) >= PATIENCE =>
            {
                self.drop_with_earlier(id);
            }
            // A check that started before the answer got lost can't know.
            (Progress::Unclear { since }, _) if started < since => {}
            (Progress::Unclear { .. }, Verdict::Arrived) => {
                self.sent(id, None, now);
                self.drop_with_earlier(id);
            }
            (Progress::Unclear { .. }, Verdict::AsBefore) => self.wait_again(id),
            (Progress::Unclear { .. }, Verdict::SomethingElse) => return self.take_back(id),
            (
                Progress::Saved { .. }
                | Progress::Waiting
                | Progress::Sending
                | Progress::Asking(..),
                _,
            ) => {}
        }
        Vec::new()
    }

    /// Jira's answer now includes this change. It then also includes the
    /// earlier ones that this one builds on, although they no longer show.
    fn drop_with_earlier(&mut self, id: ChangeId) {
        let Some(last) = self.pending.iter().find(|pending| pending.id == id) else {
            return;
        };
        let last = last.change.clone();
        self.pending.retain(|pending| {
            let earlier = pending.id < id && is_saved(pending);
            pending.id != id && !(earlier && replaces(&last, &pending.change))
        });
    }

    fn verdict(&self, pending: &Pending) -> Verdict {
        let id = pending.change.item();
        let on_board = self.is_on_board(id);
        let (arrived, as_before) = match (&pending.change, &pending.before) {
            (Change::Move { to, .. }, before) => self.compare_move(id, to, before),
            (
                Change::Rank {
                    item,
                    next_to,
                    side,
                },
                before,
            ) => {
                let mut wanted = self.order.clone();
                place(&mut wanted, item, next_to, *side);
                (
                    on_board && self.order.contains(next_to) && wanted == self.order,
                    on_board && self.follows_same_item(item, before),
                )
            }
            (Change::AssignToMe { .. }, before) => {
                let person = self.saved.get(id).and_then(|item| item.person.clone());
                (
                    person
                        .as_ref()
                        .is_some_and(|person| person.id == self.me.id),
                    on_board && *before == Before::Person(person),
                )
            }
        };
        if arrived {
            Verdict::Arrived
        } else if as_before {
            Verdict::AsBefore
        } else {
            Verdict::SomethingElse
        }
    }

    fn compare_move(&self, id: &ItemId, to: &Target, before: &Before) -> (bool, bool) {
        let Some(item) = self.saved.get(id) else {
            return (false, false);
        };
        let on_board = self.is_on_board(id);
        let sprint = match to {
            Target::Column(_) | Target::Status(_) => {
                let as_before = *before == Before::Status(item.status.clone());
                let arrived = self.is_there(&item.status, to);
                return (on_board && arrived, on_board && as_before);
            }
            Target::Sprint(sprint) => Some(sprint),
            Target::Backlog => None,
        };
        if self.board.sprints.is_none() || self.board.sprint_field.is_none() {
            let arrived = on_board != self.leads_away(to);
            return (arrived, !arrived);
        }
        let as_before = *before == Before::Sprint(item.sprint.clone());
        (item.sprint.as_ref() == sprint, as_before)
    }

    fn follows_same_item(&self, item: &ItemId, before: &Before) -> bool {
        let Before::Order(before) = before else {
            return false;
        };
        let still_here: HashSet<_> = self.order.iter().collect();
        let previous_then = before
            .iter()
            .filter(|id| still_here.contains(id))
            .take_while(|id| *id != item)
            .last();
        let previous_now = self.order.iter().take_while(|id| *id != item).last();
        previous_then == previous_now
    }

    fn is_there(&self, status: &StatusId, to: &Target) -> bool {
        match to {
            Target::Column(column) => self.board.column_of(status) == Some(*column),
            Target::Status(wanted) => status == wanted,
            Target::Sprint(_) | Target::Backlog => false,
        }
    }

    /// In the numbers, or a subtask that an item on the board still lists.
    fn is_on_board(&self, id: &ItemId) -> bool {
        self.order.contains(id)
            || self
                .order
                .iter()
                .filter_map(|item| self.saved.get(item))
                .any(|item| item.subtasks.contains(id))
    }

    fn forget_what_left(&mut self) {
        let mut stay: HashSet<ItemId> = self.order.iter().cloned().collect();
        let subtasks = self
            .order
            .iter()
            .filter_map(|id| self.saved.get(id))
            .flat_map(|item| item.subtasks.iter().cloned());
        stay.extend(subtasks);
        self.saved.retain(|id, _| stay.contains(id));
    }
}

/// Whether only the last of these two changes still shows, once Jira has both.
fn replaces(last: &Change, earlier: &Change) -> bool {
    let changes_status = |to: &Target| matches!(to, Target::Column(_) | Target::Status(_));
    match (last, earlier) {
        (Change::Rank { .. }, Change::Rank { .. }) => true,
        (
            Change::Move { item, to, .. },
            Change::Move {
                item: other,
                to: before,
                ..
            },
        ) => item == other && changes_status(to) == changes_status(before),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use rules::SprintId;

    use super::super::sample::{board, item, open, open_at, person, sprint, subtask};
    use super::*;
    use crate::change::Side;

    const SECOND: Duration = Duration::from_secs(1);

    fn ids(ids: &[&str]) -> Vec<ItemId> {
        ids.iter().map(|id| ItemId::new(*id)).collect()
    }

    fn found(started: Instant, order: &[&str], items: Vec<Item>) -> Checked {
        Checked {
            started,
            sprints: board().sprints,
            order: ids(order),
            items,
            gone: vec![],
        }
    }

    fn moved(item: &str, to: Target) -> Change {
        Change::Move {
            item: ItemId::new(item),
            to,
            answers: vec![],
        }
    }

    fn status(open: &OpenBoard, id: &str) -> String {
        let item = open.shown(&ItemId::new(id)).unwrap();
        item.status.as_str().to_owned()
    }

    #[test]
    fn takes_over_what_others_changed() {
        let mut open = open(vec![
            item("1", "open"),
            item("2", "open"),
            item("3", "open"),
        ]);
        let now = Instant::now();

        open.checked(
            found(
                now,
                &["4", "3", "1"],
                vec![item("3", "done"), item("4", "open")],
            ),
            now,
        );

        assert_eq!(open.shown_order(), ids(&["4", "3", "1"]));
        assert_eq!(status(&open, "3"), "done");
        assert_eq!(open.shown(&ItemId::new("2")), None);
        assert_eq!(open.current_since(), now);
    }

    #[test]
    fn a_new_sprint_replaces_the_old_one() {
        let mut open = open(vec![item("1", "open")]);
        let now = Instant::now();
        let mut none_running = found(now, &[], vec![]);
        none_running.sprints = Some(Sprints::default());

        open.checked(none_running, now);

        assert_eq!(open.board.running_sprint(), None);
    }

    #[test]
    fn an_old_check_is_ignored() {
        let mut open = open(vec![item("1", "open")]);
        let now = Instant::now();
        open.checked(found(now + SECOND, &["1"], vec![]), now + SECOND);

        open.checked(found(now, &[], vec![]), now + SECOND);

        assert_eq!(open.shown_order(), ids(&["1"]));
    }

    #[test]
    fn a_subtask_stays_until_its_item_no_longer_lists_it() {
        let mut parent = item("1", "open");
        parent.subtasks = ids(&["2"]);
        let mut open = open(vec![parent, subtask("2", "1", "open")]);
        let now = Instant::now();

        open.checked(found(now, &["1"], vec![]), now);
        assert!(open.shown(&ItemId::new("2")).is_some());

        open.checked(found(now, &["1"], vec![item("1", "open")]), now);
        assert!(open.shown(&ItemId::new("2")).is_none());
    }

    #[test]
    fn a_waiting_change_survives_a_check() {
        let mut open = open(vec![item("1", "open")]);
        open.change(moved("1", Target::Column(2)));
        let now = Instant::now();

        open.checked(found(now, &["1"], vec![item("1", "open")]), now);

        assert_eq!(status(&open, "1"), "done");
        assert_eq!(open.unsaved(), 1);
    }

    /// Each kind of change, and what Jira sends before and after it arrived.
    fn kinds(now: Instant) -> Vec<(Change, Checked, Checked)> {
        let start = || vec![item("1", "doing"), item("2", "doing")];
        let mine = Item {
            person: Some(super::super::sample::me()),
            ..item("1", "doing")
        };
        let rank = Change::Rank {
            item: ItemId::new("1"),
            next_to: ItemId::new("2"),
            side: Side::After,
        };
        let assign = Change::AssignToMe {
            item: ItemId::new("1"),
        };
        let old = || found(now, &["1", "2"], start());
        let in_sprint = |sprint: Option<&str>| Item {
            sprint: sprint.map(SprintId::new),
            ..item("1", "doing")
        };
        let next_sprint = Target::Sprint(SprintId::new("15"));
        vec![
            (
                moved("1", Target::Column(2)),
                old(),
                found(now, &["1", "2"], vec![item("1", "done")]),
            ),
            (
                moved("1", Target::Status(StatusId::new("testing"))),
                old(),
                found(now, &["1", "2"], vec![item("1", "testing")]),
            ),
            (
                moved("1", next_sprint),
                old(),
                found(now, &["2"], vec![in_sprint(Some("15"))]),
            ),
            (
                moved("1", Target::Backlog),
                old(),
                found(now, &["2"], vec![in_sprint(None)]),
            ),
            (rank, old(), found(now, &["2", "1"], vec![])),
            (assign, old(), found(now, &["1", "2"], vec![mine])),
        ]
    }

    fn opened(now: Instant, change: &Change) -> (OpenBoard, ChangeId) {
        let mut open = open_at(now, vec![item("1", "doing"), item("2", "doing")]);
        let id = open.change(change.clone());
        open.take_turn();
        (open, id)
    }

    /// What is on screen: the order and the shown items.
    fn screen(open: &OpenBoard) -> Vec<Item> {
        let order = open.shown_order();
        order.iter().filter_map(|id| open.shown(id)).collect()
    }

    #[test]
    fn a_saved_change_stays_until_a_check_shows_it() {
        let now = Instant::now();
        for (change, old, new) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            open.sent(id, None, now);
            let mine = screen(&open);

            open.checked(old.clone(), now + SECOND);
            open.checked(old, now + 59 * SECOND);
            assert_eq!(screen(&open), mine, "{change:?}");
            assert_eq!(open.pending().len(), 1, "{change:?}");

            open.checked(new, now + 59 * SECOND);
            assert_eq!(screen(&open), mine, "{change:?}");
            assert_eq!(open.pending().len(), 0, "{change:?}");
        }
    }

    #[test]
    fn a_saved_change_that_never_shows_goes_after_a_minute() {
        let now = Instant::now();
        for (change, old, _) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            open.sent(id, None, now);

            open.checked(old, now + 60 * SECOND);

            assert_eq!(open.pending(), [], "{change:?}");
            assert_eq!(screen(&open), [item("1", "doing"), item("2", "doing")]);
        }
    }

    #[test]
    fn a_lost_change_that_arrived_counts_as_saved() {
        let now = Instant::now();
        for (change, old, new) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            let mine = screen(&open);
            open.lost_answer(id, old.started);

            assert_eq!(open.checked(new, old.started), []);

            assert_eq!(open.pending(), [], "{change:?}");
            assert_eq!(screen(&open), mine, "{change:?}");
        }
    }

    #[test]
    fn a_lost_change_that_did_not_arrive_is_sent_again() {
        let now = Instant::now();
        for (change, old, _) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            open.lost_answer(id, old.started);

            assert_eq!(open.checked(old.clone(), old.started), []);

            assert_eq!(open.take_turn(), [(id, change)]);
        }
    }

    #[test]
    fn a_check_that_started_earlier_says_nothing_about_a_lost_change() {
        let now = Instant::now();
        for (change, old, _) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            open.lost_answer(id, old.started + SECOND);

            open.checked(old, now + 2 * SECOND);

            assert_eq!(open.take_turn(), [], "{change:?}");
            assert_eq!(open.unsaved(), 1, "{change:?}");
        }
    }

    #[test]
    fn a_lost_change_is_taken_back_if_something_else_happened() {
        let sam = Item {
            person: Some(person("sam", "Sam")),
            ..item("1", "doing")
        };
        let others = [vec![item("1", "open")], vec![], vec![sam]];
        let now = Instant::now();
        let gone = Checked {
            gone: ids(&["1"]),
            ..found(now, &["2"], vec![])
        };
        for (change, _, _) in kinds(now) {
            let (mut open, id) = opened(now, &change);
            open.lost_answer(id, now);
            assert_eq!(open.checked(gone.clone(), now), [change]);
        }
        let changes = [
            moved("1", Target::Column(2)),
            Change::Rank {
                item: ItemId::new("1"),
                next_to: ItemId::new("2"),
                side: Side::After,
            },
            Change::AssignToMe {
                item: ItemId::new("1"),
            },
        ];
        for (change, items) in changes.into_iter().zip(others) {
            let (mut open, id) = opened(now, &change);
            open.lost_answer(id, now);
            let order = ["3", "1", "2"];
            assert_eq!(open.checked(found(now, &order, items), now), [change]);
        }
    }

    #[test]
    fn a_lost_start_that_arrived_still_makes_it_mine() {
        let mut open = open(vec![item("1", "open")]);
        let id = open.change(moved("1", Target::Column(1)));
        open.take_turn();
        let now = Instant::now() + SECOND;
        open.lost_answer(id, now);

        open.checked(found(now, &["1"], vec![item("1", "testing")]), now);

        let shown = open.shown(&ItemId::new("1")).unwrap();
        assert_eq!(shown.person, Some(open.me.clone()));
        assert_eq!(shown.status.as_str(), "testing");
        let assign = Change::AssignToMe {
            item: ItemId::new("1"),
        };
        assert_eq!(
            open.take_turn().pop().map(|(_, change)| change),
            Some(assign)
        );
    }

    /// Saves these changes one after another.
    fn save_all(open: &mut OpenBoard, changes: Vec<Change>, now: Instant) {
        for change in changes {
            let id = open.change(change);
            open.take_turn();
            open.sent(id, None, now);
        }
    }

    /// Jira only shows the last of them, so waiting for the first would bring
    /// back an old place.
    #[test]
    fn the_last_of_several_changes_settles_the_earlier_ones() {
        let now = Instant::now();
        let to = |status| moved("1", Target::Status(StatusId::new(status)));
        let rank = |item, next_to| Change::Rank {
            item: ItemId::new(item),
            next_to: ItemId::new(next_to),
            side: Side::After,
        };
        for (changes, order, last) in [
            (vec![to("testing"), to("done")], ["1", "2", "3"], "done"),
            (vec![to("done"), to("doing")], ["1", "2", "3"], "doing"),
            (
                vec![rank("1", "2"), rank("3", "2")],
                ["2", "3", "1"],
                "doing",
            ),
        ] {
            let mut open = open_at(now, ["1", "2", "3"].map(|id| item(id, "doing")).into());
            save_all(&mut open, changes, now);

            open.checked(found(now, &order, vec![item("1", last)]), now + SECOND);

            assert_eq!(open.pending(), []);
            assert_eq!(status(&open, "1"), last);
            assert_eq!(open.shown_order(), ids(&order));
        }
    }

    #[test]
    fn an_arrived_change_settles_only_its_own_kind_and_item() {
        let now = Instant::now();
        let mut open = open_at(now, vec![item("1", "doing"), item("2", "doing")]);
        let assign = Change::AssignToMe {
            item: ItemId::new("1"),
        };
        let other = moved("2", Target::Column(2));
        save_all(&mut open, vec![assign.clone(), other.clone()], now);
        save_all(&mut open, vec![moved("1", Target::Column(2))], now);

        open.checked(found(now, &["1", "2"], vec![item("1", "done")]), now);

        let left: Vec<_> = open.pending().iter().map(|left| &left.change).collect();
        assert_eq!(left, [&assign, &moved("2", Target::Column(2))]);
        assert_eq!(status(&open, "2"), "done");
    }

    /// The first move ended in the second status of its column.
    #[test]
    fn a_lost_second_move_is_compared_with_where_the_first_one_ended() {
        let now = Instant::now();
        let mut open = open_at(now, vec![item("1", "done")]);
        let first = open.change(moved("1", Target::Column(1)));
        let second = open.change(moved("1", Target::Column(0)));
        open.take_turn();
        open.sent(first, Some(StatusId::new("testing")), now);
        open.take_turn();
        open.lost_answer(second, now);

        let taken_back = open.checked(found(now, &["1"], vec![item("1", "testing")]), now);

        assert_eq!(taken_back, []);
        let again = (second, moved("1", Target::Column(0)));
        assert_eq!(open.take_turn(), [again]);
    }

    #[test]
    fn a_new_sprint_does_not_hide_that_a_move_to_the_backlog_got_lost() {
        let now = Instant::now();
        let change = moved("1", Target::Backlog);
        let (mut open, id) = opened(now, &change);
        open.lost_answer(id, now);
        let moved_on = Item {
            sprint: Some(SprintId::new("15")),
            ..item("1", "doing")
        };

        let taken_back = open.checked(found(now, &["2"], vec![moved_on]), now);

        assert_eq!(taken_back, [change]);
    }

    #[test]
    fn a_move_to_a_sprint_that_started_since_has_arrived() {
        let now = Instant::now();
        let (mut open, id) = opened(now, &moved("1", Target::Sprint(SprintId::new("15"))));
        open.lost_answer(id, now);
        let there = Item {
            sprint: Some(SprintId::new("15")),
            ..item("1", "doing")
        };
        let mut checked = found(now, &["1"], vec![there]);
        checked.sprints = Some(Sprints {
            running: vec![sprint("15", "Sprint 15")],
            planned: vec![],
        });

        assert_eq!(open.checked(checked, now), []);

        assert_eq!(open.pending(), []);
        assert_eq!(open.shown_order(), ids(&["1"]));
    }

    /// Such a board has a backlog, but no sprint that says where an item is.
    #[test]
    fn a_board_without_sprints_knows_a_lost_move_by_its_list() {
        let now = Instant::now();
        for (order, arrived) in [(vec!["2"], true), (vec!["1", "2"], false)] {
            let change = moved("1", Target::Backlog);
            let mut open = open_at(now, vec![item("1", "doing"), item("2", "doing")]);
            open.board.sprints = None;
            let id = open.change(change.clone());
            open.take_turn();
            open.lost_answer(id, now);
            let mut checked = found(now, &order, vec![item("1", "doing")]);
            checked.sprints = None;

            assert_eq!(open.checked(checked, now), []);

            let again = if arrived { vec![] } else { vec![(id, change)] };
            assert_eq!(open.take_turn(), again);
        }
    }

    #[test]
    fn a_lost_rank_is_sent_again_while_a_neighbor_leaves_the_board() {
        let now = Instant::now();
        let rank = Change::Rank {
            item: ItemId::new("2"),
            next_to: ItemId::new("3"),
            side: Side::After,
        };
        for order in [vec!["1", "2", "3"], vec!["2", "3"]] {
            let mut open = open_at(now, ["1", "2", "3"].map(|id| item(id, "doing")).into());
            open.change(moved("1", Target::Backlog));
            let id = open.change(rank.clone());
            open.take_turn();
            open.lost_answer(id, now);

            assert_eq!(open.checked(found(now, &order, vec![]), now), []);

            assert_eq!(open.take_turn(), [(id, rank.clone())]);
        }
    }

    #[test]
    fn a_check_that_started_before_a_change_was_saved_does_not_settle_it() {
        let now = Instant::now();
        let rank = |item, next_to| Change::Rank {
            item: ItemId::new(item),
            next_to: ItemId::new(next_to),
            side: Side::After,
        };
        let items = ["1", "2", "3"].map(|id| item(id, "doing"));
        let mut open = open_at(now, items.into());
        save_all(
            &mut open,
            vec![rank("1", "3"), rank("3", "2")],
            now + SECOND,
        );
        let mine = open.shown_order();

        open.checked(found(now, &["1", "2", "3"], vec![]), now + SECOND);

        assert_eq!(open.shown_order(), mine);
        assert_eq!(open.pending().len(), 2);
    }

    /// Then nothing on an item says in which sprint it is.
    #[test]
    fn a_site_without_a_sprint_field_goes_by_the_list_too() {
        let now = Instant::now();
        let change = moved("1", Target::Backlog);
        let unknown = Item {
            sprint: None,
            ..item("1", "doing")
        };
        let mut open = open_at(now, vec![unknown.clone(), item("2", "doing")]);
        open.board.sprint_field = None;
        let id = open.change(change.clone());
        open.take_turn();
        open.lost_answer(id, now);

        open.checked(found(now, &["1", "2"], vec![unknown]), now);

        assert_eq!(open.take_turn(), [(id, change)]);
    }
}
