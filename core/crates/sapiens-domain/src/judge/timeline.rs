// SPDX-License-Identifier: AGPL-3.0-only
use crate::focus_stretch::FocusStretch;

#[derive(Debug, Default)]
pub(super) struct FocusTimeline {
    stretches: Vec<FocusStretch>,
}

impl FocusTimeline {
    pub fn record(&mut self, focused_app: Option<&str>, seconds_before_this_one: u64) {
        let Some(app) = focused_app.filter(|app| !app.is_empty()) else { return };
        let this_second_ends_at = seconds_before_this_one.saturating_add(1);
        match self.stretches.last_mut() {
            Some(latest) if latest.app == app && latest.to_second == seconds_before_this_one => {
                latest.to_second = this_second_ends_at;
            }
            _ => self.stretches.push(FocusStretch {
                app: app.to_string(),
                from_second: seconds_before_this_one,
                to_second: this_second_ends_at,
            }),
        }
    }

    pub fn stretches(&self) -> &[FocusStretch] {
        &self.stretches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeline_of(focus_by_second: &[Option<&str>]) -> Vec<(String, u64, u64)> {
        let mut timeline = FocusTimeline::default();
        for (second, focused_app) in focus_by_second.iter().enumerate() {
            timeline.record(*focused_app, second as u64);
        }
        timeline
            .stretches()
            .iter()
            .map(|stretch| (stretch.app.clone(), stretch.from_second, stretch.to_second))
            .collect()
    }

    #[test]
    fn consecutive_seconds_in_one_app_are_one_stretch() {
        assert_eq!(timeline_of(&[Some("Editor"), Some("Editor"), Some("Editor")]), [("Editor".into(), 0, 3)]);
    }

    #[test]
    fn a_change_of_app_starts_a_stretch_where_the_last_one_ended() {
        assert_eq!(
            timeline_of(&[Some("Meeting"), Some("Editor"), Some("Editor"), Some("Meeting")]),
            [("Meeting".into(), 0, 1), ("Editor".into(), 1, 3), ("Meeting".into(), 3, 4)]
        );
    }

    #[test]
    fn seconds_with_no_app_in_focus_are_left_out_and_split_the_stretch_around_them() {
        assert_eq!(
            timeline_of(&[None, Some("Editor"), None, None, Some("Editor"), Some("")]),
            [("Editor".into(), 1, 2), ("Editor".into(), 4, 5)]
        );
    }

    #[test]
    fn a_session_with_no_focus_at_all_has_an_empty_timeline() {
        assert_eq!(timeline_of(&[None, None]), []);
        assert_eq!(timeline_of(&[]), []);
    }
}
