//! Takes in what a check found, and settles my own changes with it.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use rules::{Item, ItemId, Sprints, StatusId};

use super::pending::{Before, ChangeId, Pending, Progress, neighbor};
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
                if verdict == Verdict::Arrived || now.duration_since(at) >= PATIENCE =>
            {
                self.pending.retain(|pending| pending.id != id);
            }
            // A check that started before the answer got lost can't know.
            (Progress::Unclear { since }, _) if started < since => {}
            (Progress::Unclear { .. }, Verdict::Arrived) => {
                self.sent(id, None, now);
                self.pending.retain(|pending| pending.id != id);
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

    fn verdict(&self, pending: &Pending) -> Verdict {
        let id = pending.change.item();
        let on_board = self.is_on_board(id);
        let (arrived, as_before) = match (&pending.change, &pending.before) {
            (Change::Move { to, .. }, before) if !self.leads_away(to) => {
                let status = self.saved.get(id).map(|item| &item.status);
                let arrived = status.is_some_and(|status| self.is_there(status, to));
                (
                    on_board && arrived,
                    on_board
                        && matches!((before, status), (Before::Status(old), Some(new)) if old == new),
                )
            }
            (Change::Move { .. }, _) => (!on_board, on_board),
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
                let after = neighbor(&self.order, item, crate::change::Side::Before);
                (
                    on_board && self.order.contains(next_to) && wanted == self.order,
                    on_board && *before == Before::Place { after },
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

#[cfg(test)]
mod tests {
    use super::super::sample::{board, item, open, person, subtask};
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
    fn kinds() -> Vec<(Change, Checked, Checked)> {
        let now = Instant::now() + SECOND;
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
        let next_sprint = Target::Sprint(rules::SprintId::new("15"));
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
            (moved("1", next_sprint), old(), found(now, &["2"], vec![])),
            (
                moved("1", Target::Backlog),
                old(),
                found(now, &["2"], vec![]),
            ),
            (rank, old(), found(now, &["2", "1"], vec![])),
            (assign, old(), found(now, &["1", "2"], vec![mine])),
        ]
    }

    fn opened(change: &Change) -> (OpenBoard, ChangeId) {
        let mut open = open(vec![item("1", "doing"), item("2", "doing")]);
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
        for (change, old, new) in kinds() {
            let (mut open, id) = opened(&change);
            let now = old.started;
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
        for (change, old, _) in kinds() {
            let (mut open, id) = opened(&change);
            let now = old.started;
            open.sent(id, None, now);

            open.checked(old, now + 60 * SECOND);

            assert_eq!(open.pending(), [], "{change:?}");
            assert_eq!(screen(&open), [item("1", "doing"), item("2", "doing")]);
        }
    }

    #[test]
    fn a_lost_change_that_arrived_counts_as_saved() {
        for (change, old, new) in kinds() {
            let (mut open, id) = opened(&change);
            let mine = screen(&open);
            open.lost_answer(id, old.started);

            assert_eq!(open.checked(new, old.started), []);

            assert_eq!(open.pending(), [], "{change:?}");
            assert_eq!(screen(&open), mine, "{change:?}");
        }
    }

    #[test]
    fn a_lost_change_that_did_not_arrive_is_sent_again() {
        for (change, old, _) in kinds() {
            let (mut open, id) = opened(&change);
            open.lost_answer(id, old.started);

            assert_eq!(open.checked(old.clone(), old.started), []);

            assert_eq!(open.take_turn(), [(id, change)]);
        }
    }

    #[test]
    fn a_check_that_started_earlier_says_nothing_about_a_lost_change() {
        for (change, old, _) in kinds() {
            let (mut open, id) = opened(&change);
            open.lost_answer(id, old.started + SECOND);

            open.checked(old, Instant::now() + 2 * SECOND);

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
        let now = Instant::now() + SECOND;
        let gone = found(now, &["2"], vec![]);
        for (change, _, _) in kinds() {
            if let Change::Move { to, .. } = &change
                && matches!(to, Target::Sprint(_) | Target::Backlog)
            {
                continue; // An item that is gone has left the board as well.
            }
            let (mut open, id) = opened(&change);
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
            let (mut open, id) = opened(&change);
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
}
