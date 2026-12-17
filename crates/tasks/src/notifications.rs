//! The notifications a Device registers for the Due dates of its Open Tasks
//! (ADR-0042). Clients only register this plan, replacing the last one, so a
//! cleared, changed, Closed or Deleted Task needs no rule of its own.

use crate::due::{Day, Now, instant};
use crate::store::Task;
use penta_base::markdown::title_text;

/// iOS keeps 64 pending local notifications; macOS gets the same.
const MAX_PENDING: usize = 64;

/// A Due date alone notifies at this hour of the Device's local day.
const DATE_ALONE_HOUR: u8 = 9;

/// One local notification to register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueNotification {
    /// The Task's id, which also identifies the notification: registering
    /// one for the same Task again replaces the last.
    pub task_id: String,
    /// The Task's Title, which is all the notification shows.
    pub title: String,
    pub at: NotifyAt,
}

/// When a notification comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyAt {
    /// A Due time: this one moment, in seconds since 1970-01-01T00:00:00Z,
    /// wherever the Device is.
    Instant { unix_seconds: i64 },
    /// A date alone: `hour`:00 on `day` by the Device's clock, in whatever
    /// zone it is in then, so travel and daylight saving keep it at 9:00.
    WallClock { day: Day, hour: u8 },
}

/// The notifications for the Due dates of `tasks`, soonest first, at most 64.
///
/// A date alone notifies at 9:00 local; a Due time at its own moment. Moments
/// not after `now` are left out. Subtasks and Blocked Tasks notify on their
/// own dates.
pub fn plan(tasks: &[Task], now: Now) -> Vec<DueNotification> {
    let mut timed: Vec<(i64, DueNotification)> = tasks
        .iter()
        .filter_map(|task| {
            let due = task.due?;
            // A date alone is judged and ordered at 9:00 in the zone of `now`,
            // which its own day may differ from by a daylight-saving hour.
            let (unix_seconds, at) = match due.time {
                Some(t) => {
                    let unix_seconds = instant(due.date, t.hour, t.minute, t.offset_minutes);
                    (unix_seconds, NotifyAt::Instant { unix_seconds })
                }
                None => (
                    instant(due.date, DATE_ALONE_HOUR, 0, now.offset_minutes),
                    NotifyAt::WallClock {
                        day: due.date,
                        hour: DATE_ALONE_HOUR,
                    },
                ),
            };
            (unix_seconds > now.unix_seconds).then(|| {
                let notification = DueNotification {
                    task_id: task.id.clone(),
                    title: title_text(&task.title),
                    at,
                };
                (unix_seconds, notification)
            })
        })
        .collect();
    timed.sort_by(|(a, x), (b, y)| (a, &x.task_id).cmp(&(b, &y.task_id)));
    timed.truncate(MAX_PENDING);
    timed.into_iter().map(|(_, n)| n).collect()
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

    fn ids(tasks: &[Task], now: Now) -> Vec<String> {
        plan(tasks, now).into_iter().map(|n| n.task_id).collect()
    }

    /// 2025-06-04T00:00:00Z: NOW (2025-06-03T10:00Z) plus 14 hours.
    const JUNE_4: i64 = 1_748_944_800 + 14 * 3600;

    #[test]
    fn a_date_alone_notifies_at_nine_on_the_clock_with_the_title_only() {
        assert_eq!(
            plan(&[task("a", alone(4))], NOW),
            [DueNotification {
                task_id: "a".into(),
                title: "Title a".into(),
                at: NotifyAt::WallClock {
                    day: day(4),
                    hour: 9
                },
            }]
        );
    }

    #[test]
    fn a_notification_shows_a_links_text_only() {
        let mut linked = task("a", alone(4));
        linked.title = "Read [the docs](https://x.y)".into();
        assert_eq!(plan(&[linked], NOW)[0].title, "Read the docs");
    }

    #[test]
    fn a_due_time_notifies_at_its_moment() {
        // 14:00 in Berlin (+02:00) is 12:00Z.
        let plan = plan(&[task("a", at(4, 14, 0, 120))], NOW);
        let unix_seconds = JUNE_4 + 12 * 3600;
        assert_eq!(plan[0].at, NotifyAt::Instant { unix_seconds });
    }

    #[test]
    fn a_zone_change_retimes_a_date_alone_but_not_a_due_time() {
        // 10:00Z is past 9:00 in UTC, but 06:00 in New York.
        let tasks = [task("today", alone(3)), task("b", at(4, 14, 0, 120))];
        let new_york = Now {
            offset_minutes: -240,
            ..NOW
        };
        assert_eq!(ids(&tasks, NOW), ["b"]);
        assert_eq!(ids(&tasks, new_york), ["today", "b"]);
        assert_eq!(plan(&tasks, NOW)[0], plan(&tasks, new_york)[1]);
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
        assert_eq!(ids(&tasks, NOW), ["later"]);
    }

    #[test]
    fn dates_alone_and_due_times_come_soonest_first() {
        let tasks = [
            task("9:30", at(4, 9, 30, 0)),
            task("9:00", alone(4)),
            task("8:30", at(4, 8, 30, 0)),
        ];
        assert_eq!(ids(&tasks, NOW), ["8:30", "9:00", "9:30"]);
    }

    #[test]
    fn only_the_soonest_64_are_kept() {
        let tasks: Vec<Task> = (1..=28)
            .rev()
            .flat_map(|d| (0..3).map(move |n| task(&format!("{d:02}-{n}"), at(d, 8 + n, 0, 0))))
            .collect();
        let mut soonest: Vec<String> = tasks.iter().map(|t| t.id.clone()).collect();
        soonest.sort();
        // June 3 at 08:00 to 10:00Z is not after NOW.
        let expected: Vec<String> = soonest.into_iter().skip(9).take(64).collect();
        assert_eq!(ids(&tasks, NOW), expected);
    }

    #[test]
    fn subtasks_and_blocked_tasks_notify_on_their_own_dates() {
        let mut sub = task("sub", alone(5));
        sub.parent = Some("a".into());
        let mut blocked = task("blocked", alone(6));
        blocked.blocked = true;
        let tasks = [task("a", alone(4)), sub, blocked];
        assert_eq!(ids(&tasks, NOW), ["a", "sub", "blocked"]);
    }
}
