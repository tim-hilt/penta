//! The notifications a Device registers for the Due dates of its Open Tasks
//! (ADR-0042). Clients only register this plan, replacing the last one, so a
//! cleared, changed, Closed or Deleted Task needs no rule of its own.

use crate::due::{Now, SECONDS_PER_DAY};
use crate::store::Task;

/// iOS keeps 64 pending local notifications; macOS gets the same.
const MAX_PENDING: usize = 64;

/// A Due date alone notifies at this hour of the Device's local day.
const DATE_ALONE_HOUR: i64 = 9;

/// One local notification to register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueNotification {
    /// Stable per Task, so registering it again replaces the last.
    pub id: String,
    /// When to notify, in seconds since 1970-01-01T00:00:00Z.
    pub unix_seconds: i64,
    /// The Task's Title, which is all the notification shows.
    pub title: String,
    pub task_id: String,
}

/// The notifications for the Due dates of `tasks`, soonest first, at most 64.
///
/// A date alone notifies at 9:00 in the zone of `now`; a Due time at its own
/// moment, wherever the Device is. Moments not after `now` are left out.
/// Subtasks and Blocked Tasks notify on their own dates.
pub fn plan(tasks: &[Task], now: Now) -> Vec<DueNotification> {
    let mut plan: Vec<DueNotification> = tasks
        .iter()
        .filter_map(|task| {
            let due = task.due?;
            let day_start = due.date.epoch_days() * SECONDS_PER_DAY;
            let unix_seconds = match due.time {
                Some(t) => {
                    day_start + i64::from(t.hour) * 3600 + i64::from(t.minute) * 60
                        - i64::from(t.offset_minutes) * 60
                }
                None => day_start + DATE_ALONE_HOUR * 3600 - i64::from(now.offset_minutes) * 60,
            };
            (unix_seconds > now.unix_seconds).then(|| DueNotification {
                id: task.id.clone(),
                unix_seconds,
                title: task.title.clone(),
                task_id: task.id.clone(),
            })
        })
        .collect();
    plan.sort_by(|a, b| (a.unix_seconds, &a.id).cmp(&(b.unix_seconds, &b.id)));
    plan.truncate(MAX_PENDING);
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::{Day, Due, NOW, TimeOfDay};

    fn task(id: &str, due: Option<Due>) -> Task {
        Task {
            id: id.into(),
            title: format!("Title {id}"),
            priority: 4,
            due,
            description: String::new(),
            tags: vec![],
            parent: None,
            blocked: false,
            blocked_by: vec![],
        }
    }

    fn day(d: u8) -> Day {
        Day {
            year: 2025,
            month: 6,
            day: d,
        }
    }

    fn at(d: u8, hour: u8, minute: u8, offset_minutes: i16) -> Option<Due> {
        Some(Due {
            date: day(d),
            time: Some(TimeOfDay {
                hour,
                minute,
                offset_minutes,
            }),
        })
    }

    fn alone(d: u8) -> Option<Due> {
        Some(Due {
            date: day(d),
            time: None,
        })
    }

    fn moments(tasks: &[Task], now: Now) -> Vec<(String, i64)> {
        plan(tasks, now)
            .into_iter()
            .map(|n| (n.id, n.unix_seconds))
            .collect()
    }

    /// 2025-06-04T00:00:00Z: NOW (2025-06-03T10:00Z) plus 14 hours.
    const JUNE_4: i64 = 1_748_944_800 + 14 * 3600;

    #[test]
    fn a_date_alone_notifies_at_nine_local_with_the_title_only() {
        let plan = plan(&[task("a", alone(4))], NOW);
        assert_eq!(
            plan,
            [DueNotification {
                id: "a".into(),
                unix_seconds: JUNE_4 + 9 * 3600,
                title: "Title a".into(),
                task_id: "a".into(),
            }]
        );
    }

    #[test]
    fn a_due_time_notifies_at_its_moment() {
        // 14:00 in Berlin (+02:00) is 12:00Z.
        let tasks = [task("a", at(4, 14, 0, 120))];
        assert_eq!(moments(&tasks, NOW), [("a".into(), JUNE_4 + 12 * 3600)]);
    }

    #[test]
    fn a_zone_change_retimes_a_date_alone_but_not_a_due_time() {
        let tasks = [task("a", alone(4)), task("b", at(4, 14, 0, 120))];
        let new_york = Now {
            offset_minutes: -240,
            ..NOW
        };
        let moment = |now, id: &str| {
            let found = plan(&tasks, now).into_iter().find(|n| n.id == id);
            found.unwrap().unix_seconds
        };
        assert_eq!(moment(new_york, "a") - moment(NOW, "a"), 4 * 3600);
        assert_eq!(moment(new_york, "b"), moment(NOW, "b"));
    }

    #[test]
    fn moments_not_after_now_are_left_out() {
        let tasks = [
            task("past", alone(3)),
            task("earlier", at(3, 9, 0, 0)),
            task("exactly now", at(3, 10, 0, 0)),
            task("later", at(3, 10, 1, 0)),
            task("none", None),
        ];
        assert_eq!(
            moments(&tasks, NOW),
            [("later".into(), NOW.unix_seconds + 60)]
        );
    }

    #[test]
    fn only_the_soonest_64_are_kept_soonest_first() {
        let tasks: Vec<Task> = (1..=28)
            .rev()
            .flat_map(|d| {
                (0..3).map(move |n| task(&format!("{d:02}-{n}"), at(d.max(4), 8 + n, 0, 0)))
            })
            .collect();
        let plan = plan(&tasks, NOW);
        assert_eq!(plan.len(), 64);
        assert!(
            plan.windows(2)
                .all(|w| w[0].unix_seconds <= w[1].unix_seconds)
        );
        assert_eq!(plan[0].id, "01-0");
    }

    #[test]
    fn subtasks_and_blocked_tasks_notify_on_their_own_dates() {
        let mut sub = task("sub", alone(5));
        sub.parent = Some("a".into());
        let mut blocked = task("blocked", alone(6));
        blocked.blocked = true;
        let tasks = [task("a", alone(4)), sub, blocked];
        let ids: Vec<_> = plan(&tasks, NOW).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, ["a", "sub", "blocked"]);
    }
}
