// SPDX-License-Identifier: AGPL-3.0-only
const CLASSES_OF_THE_SURFACES_OF_THE_SHELL: &[&str] =
    &["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", CLASS_OF_THE_WINDOW_OF_AN_APP_FROM_THE_STORE];
const CLASS_OF_THE_FRAME_AROUND_AN_APP_FROM_THE_STORE: &str = "ApplicationFrameWindow";
pub(crate) const CLASS_OF_THE_WINDOW_OF_AN_APP_FROM_THE_STORE: &str = "Windows.UI.Core.CoreWindow";
const DOTS_PER_INCH_WITHOUT_SCALING: f64 = 96.0;
const SHOWN_TO_EVERY_CAPTURE: u32 = 0;
const FULLY_OPAQUE: f64 = 255.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Place {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WindowAsWindowsDescribesIt {
    pub place: Place,
    pub dots_per_inch: Option<u32>,
    pub is_visible: bool,
    pub is_minimised: bool,
    pub is_cloaked: bool,
    pub is_always_on_top: bool,
    pub opacity_out_of_255: Option<u8>,
    pub display_affinity: Option<u32>,
}

pub(crate) fn is_a_surface_of_the_shell(class: &str) -> bool {
    CLASSES_OF_THE_SURFACES_OF_THE_SHELL.contains(&class)
}

pub(crate) fn is_the_frame_around_an_app_from_the_store(class: &str) -> bool {
    class == CLASS_OF_THE_FRAME_AROUND_AN_APP_FROM_THE_STORE
}

pub(crate) fn place_to_measure(
    is_read_in_physical_pixels: bool,
    visible_frame: impl FnOnce() -> Option<Place>,
    whole_window: impl FnOnce() -> Option<Place>,
) -> Option<Place> {
    let visible_frame = if is_read_in_physical_pixels { visible_frame() } else { None };
    visible_frame.or_else(whole_window)
}

pub(crate) fn pid_of_the_app_shown(pid_of_the_window: u32, pid_of_the_app_inside_its_frame: Option<u32>) -> u32 {
    pid_of_the_app_inside_its_frame.filter(|pid| *pid != 0).unwrap_or(pid_of_the_window)
}

impl Place {
    fn overlaps(&self, other: &Place) -> bool {
        self.left < other.right && self.right > other.left && self.top < other.bottom && self.bottom > other.top
    }
}

impl WindowAsWindowsDescribesIt {
    pub fn size_in_points(&self) -> Option<(f64, f64)> {
        let (width, height) =
            (self.place.right.checked_sub(self.place.left)?, self.place.bottom.checked_sub(self.place.top)?);
        let points_in_a_pixel = match self.dots_per_inch {
            Some(dots_per_inch) if dots_per_inch > 0 => DOTS_PER_INCH_WITHOUT_SCALING / f64::from(dots_per_inch),
            _ => 1.0,
        };
        (width > 0 && height > 0).then(|| (f64::from(width) * points_in_a_pixel, f64::from(height) * points_in_a_pixel))
    }

    pub fn is_on_screen(&self, whole_screen: &Place) -> bool {
        self.is_visible && !self.is_minimised && !self.is_cloaked && self.place.overlaps(whole_screen)
    }

    pub fn is_normal_level(&self) -> bool {
        !self.is_always_on_top
    }

    pub fn alpha(&self) -> f64 {
        self.opacity_out_of_255.map_or(1.0, |opacity| f64::from(opacity) / FULLY_OPAQUE)
    }

    pub fn is_hidden_from_capture(&self) -> bool {
        self.display_affinity.is_some_and(|affinity| affinity != SHOWN_TO_EVERY_CAPTURE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE_SCREEN: Place = Place { left: 0, top: 0, right: 1920, bottom: 1080 };

    fn window_at(place: Place) -> WindowAsWindowsDescribesIt {
        WindowAsWindowsDescribesIt {
            place,
            dots_per_inch: Some(96),
            is_visible: true,
            is_minimised: false,
            is_cloaked: false,
            is_always_on_top: false,
            opacity_out_of_255: None,
            display_affinity: Some(0),
        }
    }

    fn window() -> WindowAsWindowsDescribesIt {
        window_at(Place { left: 100, top: 100, right: 500, bottom: 400 })
    }

    #[test]
    fn the_surfaces_of_the_shell_are_told_by_their_class() {
        assert!(is_a_surface_of_the_shell("Shell_TrayWnd"));
        assert!(is_a_surface_of_the_shell("Progman"));
        assert!(!is_a_surface_of_the_shell("Chrome_WidgetWin_1"));
        assert!(!is_a_surface_of_the_shell("shell_traywnd"), "a class is compared as Windows wrote it");
        assert!(!is_a_surface_of_the_shell(""));
    }

    #[test]
    fn a_window_of_an_app_from_the_store_belongs_to_the_app_inside_the_frame_and_not_to_the_frame() {
        assert!(is_the_frame_around_an_app_from_the_store("ApplicationFrameWindow"));
        assert!(!is_the_frame_around_an_app_from_the_store(CLASS_OF_THE_WINDOW_OF_AN_APP_FROM_THE_STORE));
        assert_eq!(pid_of_the_app_shown(40, Some(70)), 70);
        assert_eq!(pid_of_the_app_shown(40, None), 40, "no app was found inside the frame");
        assert_eq!(pid_of_the_app_shown(40, Some(0)), 40, "the window inside is gone");
    }

    #[test]
    fn a_window_is_measured_by_its_visible_frame_without_the_borders_windows_does_not_draw() {
        let visible_frame = Place { left: 107, top: 100, right: 493, bottom: 393 };
        let whole_window = Place { left: 100, top: 100, right: 500, bottom: 400 };
        assert_eq!(place_to_measure(true, || Some(visible_frame), || Some(whole_window)), Some(visible_frame));
        assert_eq!(
            place_to_measure(true, || None, || Some(whole_window)),
            Some(whole_window),
            "the visible frame could not be read"
        );
    }

    #[test]
    fn the_visible_frame_is_not_used_unless_every_place_and_scale_is_read_in_physical_pixels() {
        let whole_window = Place { left: 100, top: 100, right: 500, bottom: 400 };
        let place = place_to_measure(false, || panic!("the frame is in physical pixels"), || Some(whole_window));
        assert_eq!(place, Some(whole_window));
    }

    #[test]
    fn without_scaling_a_pixel_is_a_point() {
        assert_eq!(window().size_in_points(), Some((400.0, 300.0)));
    }

    #[test]
    fn the_size_is_in_points_whatever_the_scale_of_the_display() {
        let at_twice_the_size = WindowAsWindowsDescribesIt { dots_per_inch: Some(192), ..window() };
        assert_eq!(at_twice_the_size.size_in_points(), Some((200.0, 150.0)));

        let at_one_and_a_half = WindowAsWindowsDescribesIt {
            dots_per_inch: Some(144),
            ..window_at(Place { left: 0, top: 0, right: 60, bottom: 150 })
        };
        assert_eq!(at_one_and_a_half.size_in_points(), Some((40.0, 100.0)));
    }

    #[test]
    fn a_scale_that_could_not_be_read_leaves_the_size_as_windows_gave_it() {
        assert_eq!(
            WindowAsWindowsDescribesIt { dots_per_inch: None, ..window() }.size_in_points(),
            Some((400.0, 300.0))
        );
        assert_eq!(
            WindowAsWindowsDescribesIt { dots_per_inch: Some(0), ..window() }.size_in_points(),
            Some((400.0, 300.0))
        );
    }

    #[test]
    fn a_window_with_no_width_or_no_height_has_no_size() {
        assert_eq!(window_at(Place { left: 100, top: 100, right: 100, bottom: 400 }).size_in_points(), None);
        assert_eq!(window_at(Place { left: 100, top: 100, right: 500, bottom: 100 }).size_in_points(), None);
        assert_eq!(window_at(Place { left: 500, top: 100, right: 100, bottom: 400 }).size_in_points(), None);
        assert_eq!(window_at(Place { left: i32::MIN, top: 0, right: i32::MAX, bottom: 10 }).size_in_points(), None);
        assert_eq!(window_at(Place { left: 0, top: 0, right: 1, bottom: 1 }).size_in_points(), Some((1.0, 1.0)));
    }

    #[test]
    fn a_window_is_on_screen_when_it_is_shown_and_any_part_of_it_is_on_a_display() {
        assert!(window().is_on_screen(&WHOLE_SCREEN));
        assert!(window_at(Place { left: -399, top: 100, right: 1, bottom: 400 }).is_on_screen(&WHOLE_SCREEN));
        assert!(window_at(Place { left: 1919, top: 1079, right: 2400, bottom: 1400 }).is_on_screen(&WHOLE_SCREEN));
    }

    #[test]
    fn a_window_that_only_touches_the_edge_of_the_displays_or_is_beyond_them_is_off_screen() {
        assert!(!window_at(Place { left: -400, top: 100, right: 0, bottom: 400 }).is_on_screen(&WHOLE_SCREEN));
        assert!(!window_at(Place { left: 1920, top: 100, right: 2320, bottom: 400 }).is_on_screen(&WHOLE_SCREEN));
        assert!(!window_at(Place { left: 100, top: -300, right: 500, bottom: 0 }).is_on_screen(&WHOLE_SCREEN));
        assert!(!window_at(Place { left: 100, top: 1080, right: 500, bottom: 1380 }).is_on_screen(&WHOLE_SCREEN));
        assert!(
            !window_at(Place { left: -32000, top: -32000, right: -31840, bottom: -31972 }).is_on_screen(&WHOLE_SCREEN)
        );
    }

    #[test]
    fn a_window_that_is_not_visible_or_is_minimised_or_cloaked_is_off_screen() {
        assert!(!WindowAsWindowsDescribesIt { is_visible: false, ..window() }.is_on_screen(&WHOLE_SCREEN));
        assert!(!WindowAsWindowsDescribesIt { is_minimised: true, ..window() }.is_on_screen(&WHOLE_SCREEN));
        assert!(!WindowAsWindowsDescribesIt { is_cloaked: true, ..window() }.is_on_screen(&WHOLE_SCREEN));
    }

    #[test]
    fn a_window_kept_above_the_others_is_not_at_the_normal_level() {
        assert!(window().is_normal_level());
        assert!(!WindowAsWindowsDescribesIt { is_always_on_top: true, ..window() }.is_normal_level());
    }

    #[test]
    fn alpha_runs_from_nothing_to_one_and_a_window_that_sets_none_is_solid() {
        assert!((window().alpha() - 1.0).abs() < f64::EPSILON);
        assert!((WindowAsWindowsDescribesIt { opacity_out_of_255: Some(255), ..window() }.alpha() - 1.0).abs() < 1e-9);
        assert!(WindowAsWindowsDescribesIt { opacity_out_of_255: Some(0), ..window() }.alpha().abs() < 1e-9);
        assert!((WindowAsWindowsDescribesIt { opacity_out_of_255: Some(51), ..window() }.alpha() - 0.2).abs() < 1e-9);
    }

    #[test]
    fn a_window_hides_from_capture_when_its_display_affinity_is_any_other_than_none() {
        assert!(!window().is_hidden_from_capture());
        assert!(WindowAsWindowsDescribesIt { display_affinity: Some(0x1), ..window() }.is_hidden_from_capture());
        assert!(WindowAsWindowsDescribesIt { display_affinity: Some(0x11), ..window() }.is_hidden_from_capture());
        assert!(
            !WindowAsWindowsDescribesIt { display_affinity: None, ..window() }.is_hidden_from_capture(),
            "an affinity that could not be read is not said to hide"
        );
    }
}
