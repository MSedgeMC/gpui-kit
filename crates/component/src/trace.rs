//! A compact disclosure row for one step of agent work.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
};
use rust_i18n::t;

use crate::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    collapsible::Collapsible,
    h_flex, v_flex,
};

/// The progress of one step shown by a [`Trace`].
///
/// Non-exhaustive: later states, such as a cancelled step or one waiting for
/// approval, are added without a breaking change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TraceStatus {
    /// The step is still running.
    #[default]
    Running,
    /// The step finished successfully.
    Done,
    /// The step failed.
    Failed,
}

impl TraceStatus {
    /// The text that accompanies the status glyph.
    ///
    /// A status always draws this label next to its glyph, so color is never
    /// the only cue.
    pub fn label(self) -> SharedString {
        match self {
            Self::Running => t!("Trace.Running").into(),
            Self::Done => t!("Trace.Done").into(),
            Self::Failed => t!("Trace.Failed").into(),
        }
    }

    /// The glyph drawn next to [`Self::label`].
    pub fn icon(self) -> IconName {
        match self {
            Self::Running => IconName::LoaderCircle,
            Self::Done => IconName::CircleCheck,
            Self::Failed => IconName::CircleX,
        }
    }

    /// Whether the step has stopped running, whether it succeeded or failed.
    pub fn is_finished(self) -> bool {
        !matches!(self, Self::Running)
    }

    /// The color of the glyph and label.
    fn color(self, theme: &crate::Theme) -> Hsla {
        match self {
            Self::Running => theme.info,
            Self::Done => theme.success,
            Self::Failed => theme.danger,
        }
    }
}

/// One step of agent work as a compact row: a leading icon, a title, an
/// optional description and status, and an optional detail revealed by a
/// disclosure.
///
/// `Trace` is controlled. The application owns the open state and receives
/// the requested change through [`Self::on_toggle`]; the row never changes
/// its own state.
#[derive(IntoElement)]
pub struct Trace {
    id: ElementId,
    style: StyleRefinement,
    icon: Option<Icon>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    status: Option<TraceStatus>,
    open: bool,
    on_toggle: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
    content: Option<AnyElement>,
}

impl Trace {
    /// Create a trace row with the given identity.
    ///
    /// The identity names the disclosure in the accessibility tree, so it has
    /// to stay stable across frames.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            icon: None,
            title: None,
            description: None,
            status: None,
            open: false,
            on_toggle: None,
            content: None,
        }
    }

    /// Set the leading icon.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set the title.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Set a secondary line under the title.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Set the status shown at the trailing edge.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Set whether the detail is revealed.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Handle a requested change of the open state.
    ///
    /// The row calls this with the state it wants (`!open`) when the header is
    /// clicked or activated with Enter or Space, since the application owns
    /// the state.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Set the detail revealed while [`Self::open`] is true.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Whether this row has a detail to disclose.
    pub fn has_content(&self) -> bool {
        self.content.is_some()
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Trace {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let has_content = self.has_content();
        let open = self.open;
        let next_open = !open;
        let on_toggle = self.on_toggle;

        v_flex()
            .w_full()
            .refine_style(&self.style)
            .child(
                Button::new(self.id)
                    .ghost()
                    .w_full()
                    .when_some(on_toggle, |this, on_toggle| {
                        this.on_click(move |_, window, cx| on_toggle(&next_open, window, cx))
                    })
                    .when(has_content, |this| this.aria_expanded(open))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .when_some(self.icon, |this, icon| this.child(icon.xsmall()))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .when_some(self.title, |this, title| {
                                        this.child(div().min_w_0().child(title))
                                    })
                                    .when_some(self.description, |this, description| {
                                        this.child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child(description),
                                        )
                                    }),
                            )
                            .when_some(self.status, |this, status| {
                                this.child(render_status(status, &theme))
                            })
                            .when(has_content, |this| {
                                this.child(
                                    Icon::new(if open {
                                        IconName::ChevronDown
                                    } else {
                                        IconName::ChevronRight
                                    })
                                    .xsmall()
                                    .text_color(theme.muted_foreground),
                                )
                            }),
                    ),
            )
            .when_some(self.content, |this, content| {
                this.child(
                    Collapsible::new()
                        .open(open)
                        .content(div().pl_6().child(content)),
                )
            })
    }
}

/// The status at the trailing edge of a [`Trace`]: a glyph and its label.
fn render_status(status: TraceStatus, theme: &crate::Theme) -> impl IntoElement {
    h_flex()
        .gap_1()
        .items_center()
        .text_xs()
        .text_color(theme.muted_foreground)
        .child(
            Icon::new(status.icon())
                .xsmall()
                .text_color(status.color(theme)),
        )
        .child(status.label())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    use gpui::{Context, InteractiveElement as _, Modifiers, Render, point, px};
    use gpui_kit_assets::IconNamed as _;

    #[gpui::test]
    fn test_trace_builder(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);

        let trace = Trace::new("trace")
            .icon(IconName::Bot)
            .title("Read the file")
            .description("src/main.rs")
            .status(TraceStatus::Failed)
            .open(true)
            .on_toggle(|_, _, _| {})
            .content(div().child("detail"));

        assert!(trace.icon.is_some());
        assert!(trace.title.is_some());
        assert!(trace.description.is_some());
        assert_eq!(trace.status, Some(TraceStatus::Failed));
        assert!(trace.open);
        assert!(trace.on_toggle.is_some());
        assert!(trace.has_content());
    }

    #[gpui::test]
    fn a_status_pairs_a_distinct_glyph_label_and_color(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);

        let statuses = [TraceStatus::Running, TraceStatus::Done, TraceStatus::Failed];
        let (labels, icons, colors) = cx.update(|cx| {
            let theme = cx.theme();
            statuses
                .iter()
                .map(|status| (status.label(), status.icon(), status.color(theme)))
                .fold(
                    (Vec::new(), Vec::new(), Vec::new()),
                    |(mut labels, mut icons, mut colors), (label, icon, color)| {
                        labels.push(label);
                        icons.push(icon.path());
                        colors.push(color);
                        (labels, icons, colors)
                    },
                )
        });

        for pair in 0..statuses.len() {
            for other in pair + 1..statuses.len() {
                assert_ne!(labels[pair], labels[other], "labels must be distinct");
                assert_ne!(icons[pair], icons[other], "glyphs must be distinct");
                assert_ne!(colors[pair], colors[other], "colors must be distinct");
            }
            assert!(!labels[pair].is_empty());
        }

        assert!(!TraceStatus::Running.is_finished());
        assert!(TraceStatus::Done.is_finished());
        assert!(TraceStatus::Failed.is_finished());
    }

    #[gpui::test]
    fn only_a_trace_with_detail_is_a_disclosure(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);

        assert!(!Trace::new("trace").has_content());
        assert!(
            Trace::new("trace")
                .content(div().child("detail"))
                .has_content()
        );
    }

    struct ToggleHarness {
        open: bool,
        requested: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for ToggleHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let requested = self.requested.clone();
            div().tab_group().size(px(200.)).child(
                Trace::new("trace")
                    .title("Read the file")
                    .status(TraceStatus::Done)
                    .open(self.open)
                    .on_toggle(move |open, _, _| requested.borrow_mut().push(*open))
                    .content(div().child("detail")),
            )
        }
    }

    #[gpui::test]
    fn the_header_requests_the_inverse_of_the_controlled_state(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let requested = Rc::new(RefCell::new(Vec::new()));
        let (view, cx) = cx.add_window_view({
            let requested = requested.clone();
            move |_, _| ToggleHarness {
                open: false,
                requested,
            }
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
        assert_eq!(&*requested.borrow(), &[true], "a closed trace asks to open");

        view.update(cx, |view, cx| {
            view.open = true;
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
        assert_eq!(
            requested.borrow().last(),
            Some(&false),
            "an open trace asks to close"
        );
    }
}
