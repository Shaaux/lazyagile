use std::collections::HashMap;

use crate::StatusId;

/// Which moves a project allows, as far as I may see them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workflow {
    /// From and to. Without a from, the move is allowed from every status.
    pub moves: Vec<(Option<StatusId>, StatusId)>,
}

/// The status to move to first, on the shortest way from one status to
/// another. That is the other one itself if there is a direct move, and
/// `None` if there is no way.
pub fn first_stop(workflow: &Workflow, from: &StatusId, to: &StatusId) -> Option<StatusId> {
    // The first stop on the way to every status we reached so far.
    let mut reached: HashMap<&StatusId, &StatusId> = HashMap::new();
    let mut here = vec![from];
    // Every round is one move further, and no way needs more moves than exist.
    for _ in &workflow.moves {
        let mut next = Vec::new();
        for (start, end) in &workflow.moves {
            let Some(start) = here
                .iter()
                .find(|here| start.as_ref().is_none_or(|start| start == **here))
            else {
                continue;
            };
            // Going back to the start is never on the shortest way.
            if end != from && !reached.contains_key(end) {
                let first = reached.get(start).copied().unwrap_or(end);
                reached.insert(end, first);
                next.push(end);
            }
        }
        if let Some(first) = reached.get(to) {
            return Some((*first).clone());
        }
        here = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workflow(moves: &[(&str, &str)]) -> Workflow {
        let from = |name: &str| (name != "*").then(|| StatusId::new(name));
        Workflow {
            moves: moves
                .iter()
                .map(|(start, end)| (from(start), StatusId::new(*end)))
                .collect(),
        }
    }

    fn stop(moves: &[(&str, &str)], from: &str, to: &str) -> Option<String> {
        first_stop(&workflow(moves), &StatusId::new(from), &StatusId::new(to))
            .map(|status| status.as_str().to_owned())
    }

    #[test]
    fn a_direct_move_needs_no_other_status() {
        assert_eq!(
            stop(&[("open", "done")], "open", "done").as_deref(),
            Some("done")
        );
    }

    #[test]
    fn names_the_first_of_several_steps() {
        let moves = [("open", "doing"), ("doing", "testing"), ("testing", "done")];

        assert_eq!(stop(&moves, "open", "done").as_deref(), Some("doing"));
        assert_eq!(stop(&moves, "doing", "done").as_deref(), Some("testing"));
    }

    #[test]
    fn takes_the_shortest_way() {
        let moves = [
            ("open", "doing"),
            ("doing", "testing"),
            ("testing", "done"),
            ("open", "ready"),
            ("ready", "done"),
        ];

        assert_eq!(stop(&moves, "open", "done").as_deref(), Some("ready"));
    }

    #[test]
    fn some_moves_are_allowed_from_everywhere() {
        let moves = [("*", "testing"), ("testing", "done")];

        assert_eq!(stop(&moves, "open", "done").as_deref(), Some("testing"));
    }

    #[test]
    fn does_not_go_back_to_the_start() {
        let moves = [("*", "open"), ("open", "doing"), ("doing", "done")];

        assert_eq!(stop(&moves, "open", "done").as_deref(), Some("doing"));
    }

    #[test]
    fn there_can_be_no_way() {
        assert_eq!(stop(&[("done", "open")], "open", "done"), None);
        assert_eq!(stop(&[], "open", "done"), None);
    }

    #[test]
    fn a_circle_ends() {
        let moves = [("open", "doing"), ("doing", "open"), ("doing", "doing")];

        assert_eq!(stop(&moves, "open", "done"), None);
    }
}
