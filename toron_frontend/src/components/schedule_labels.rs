//! French texts about the schedule of tasks.

use crate::models::{
    LocalDate, LocalDateTime, ScheduleDraftError, ScheduleKind, TaskSchedule, Weekday,
};

fn weekday_label(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "lun.",
        Weekday::Tuesday => "mar.",
        Weekday::Wednesday => "mer.",
        Weekday::Thursday => "jeu.",
        Weekday::Friday => "ven.",
        Weekday::Saturday => "sam.",
        Weekday::Sunday => "dim.",
    }
}

fn month_label(month: u32) -> &'static str {
    match month {
        1 => "janv.",
        2 => "févr.",
        3 => "mars",
        4 => "avr.",
        5 => "mai",
        6 => "juin",
        7 => "juil.",
        8 => "août",
        9 => "sept.",
        10 => "oct.",
        11 => "nov.",
        _ => "déc.",
    }
}

fn relative_day_label(date: LocalDate, today: LocalDate) -> Option<&'static str> {
    match today.days_until(date) {
        -1 => Some("hier"),
        0 => Some("aujourd'hui"),
        1 => Some("demain"),
        _ => None,
    }
}

fn calendar_day_label(date: LocalDate, today: LocalDate) -> String {
    let day = format!(
        "{} {} {}",
        weekday_label(date.weekday()),
        date.day(),
        month_label(date.month())
    );
    if date.year() == today.year() {
        day
    } else {
        format!("{day} {}", date.year())
    }
}

/// Returns `date` as read on `today`: "aujourd'hui", "demain", "ven. 8 janv.", with the year
/// when it is another one.
pub fn day_label(date: LocalDate, today: LocalDate) -> String {
    relative_day_label(date, today).map_or_else(|| calendar_day_label(date, today), str::to_owned)
}

fn moment_label(moment: LocalDateTime, today: LocalDate) -> String {
    format!("{} à {}", day_label(moment.date, today), moment.time)
}

/// Returns the French label of `schedule` as read on `today`, such as "pour demain" or
/// "ven. 8 janv. à 14:00".
pub fn schedule_label(schedule: TaskSchedule, today: LocalDate) -> String {
    match schedule {
        TaskSchedule::Whenever => "sans date".to_owned(),
        TaskSchedule::Deadline(date) => match relative_day_label(date, today) {
            Some(day) => format!("pour {day}"),
            None => format!("pour le {}", calendar_day_label(date, today)),
        },
        TaskSchedule::At(moment) => moment_label(moment, today),
        TaskSchedule::Window(window) => {
            let (start, end) = (window.start(), window.end());
            if start.date == end.date {
                format!(
                    "{}, {} – {}",
                    day_label(start.date, today),
                    start.time,
                    end.time
                )
            } else {
                format!(
                    "{} → {}",
                    moment_label(start, today),
                    moment_label(end, today)
                )
            }
        }
    }
}

/// Returns the French name of a kind of schedule in the form.
pub fn schedule_kind_label(kind: ScheduleKind) -> &'static str {
    match kind {
        ScheduleKind::Whenever => "Sans date",
        ScheduleKind::Deadline => "Date limite",
        ScheduleKind::At => "Date et heure",
        ScheduleKind::Window => "Créneau",
    }
}

/// Returns the French message shown when the schedule typed in a form is rejected.
pub fn schedule_error_label(error: ScheduleDraftError) -> &'static str {
    match error {
        ScheduleDraftError::InvalidDate => "Choisis une date valide.",
        ScheduleDraftError::InvalidTime => "Choisis une heure valide.",
        ScheduleDraftError::InvalidMoment => "Choisis une date et une heure valides.",
        ScheduleDraftError::InvalidWindow => "Choisis un début et une fin valides.",
        ScheduleDraftError::EndsBeforeStart => "La fin doit être après le début.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(schedule: &str) -> String {
        let today = LocalDate::parse("2027-01-02").expect("date");
        schedule_label(TaskSchedule::parse(schedule).expect(schedule), today)
    }

    #[test]
    fn labels_every_kind_of_schedule() {
        for (schedule, expected) in [
            ("whenever", "sans date"),
            ("deadline:2027-01-02", "pour aujourd'hui"),
            ("deadline:2027-01-08", "pour le ven. 8 janv."),
            ("at:2027-01-03T14:00", "demain à 14:00"),
            ("at:2026-12-31T09:05", "jeu. 31 déc. 2026 à 09:05"),
            (
                "window:2027-01-02T14:00/2027-01-02T15:30",
                "aujourd'hui, 14:00 – 15:30",
            ),
            (
                "window:2027-01-01T22:00/2027-01-05T08:00",
                "hier à 22:00 → mar. 5 janv. à 08:00",
            ),
        ] {
            assert_eq!(label(schedule), expected);
        }
    }

    #[test]
    fn labels_every_kind_and_error_of_the_form() {
        for kind in ScheduleKind::ALL {
            assert!(!schedule_kind_label(kind).is_empty());
        }
        assert_eq!(
            schedule_error_label(ScheduleDraftError::EndsBeforeStart),
            "La fin doit être après le début."
        );
    }
}
