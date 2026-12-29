use eframe::egui::{Context, Id};

/// Which way a window's content runs, as its language is written: where a
/// row starts, and on which side the canvas's left is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutDirection {
    #[default]
    LeftToRight,
    /// As Hebrew is written: what the canvas draws on the left is on the
    /// right.
    RightToLeft,
}

impl LayoutDirection {
    /// Makes it the direction of every window of `context`, for whatever
    /// paints in them to read with [`LayoutDirection::of`].
    pub fn install(self, context: &Context) {
        context.data_mut(|data| data.insert_temp(Id::NULL, self));
    }

    /// The direction installed in `context`: left to right when none was.
    pub fn of(context: &Context) -> LayoutDirection {
        context.data(|data| data.get_temp(Id::NULL)).unwrap_or_default()
    }

    pub fn is_right_to_left(self) -> bool {
        match self {
            LayoutDirection::LeftToRight => false,
            LayoutDirection::RightToLeft => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_without_an_installed_direction_runs_left_to_right() {
        // Setup SUT
        let context = Context::default();

        // Exercise and verify
        assert_eq!(LayoutDirection::of(&context), LayoutDirection::LeftToRight);
    }

    #[test]
    fn a_context_runs_in_the_direction_installed_in_it() {
        // Setup SUT
        let context = Context::default();

        // Exercise
        LayoutDirection::RightToLeft.install(&context);

        // Verify
        assert_eq!(LayoutDirection::of(&context), LayoutDirection::RightToLeft);
    }
}
