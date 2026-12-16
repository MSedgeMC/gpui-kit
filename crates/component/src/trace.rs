//! A controlled, one-line record of one step an agent takes.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, percentage, prelude::FluentBuilder as _, relative, rems,
};

use crate::styled::ThemeStyled as _;
use crate::{
    ActiveTheme as _, Icon, IconName, Sizable, Size, StyledExt as _, h_flex, shimmer::ShimmerText,
    spinner::Spinner, styled::is_focus_visible, v_flex,
};
use gpui_base::LogicalStyledExt as _;

/// The state of one step in a [`Trace`].
///
/// A status is always shown as a glyph next to a text label, so its meaning
/// never depends on color alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceStatus {
    /// The step is still running.
    Running,
    /// The step finished successfully.
    Done,
    /// The step failed.
    Failed,
}

impl TraceStatus {
    /// The text label shown next to the status glyph.
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    /// The glyph shown next to the status label.
    pub fn icon(self) -> IconName {
        match self {
            Self::Running => IconName::Loader,
            Self::Done => IconName::Check,
            Self::Failed => IconName::Close,
        }
    }
}

/// A controlled row for one step of an agent's work.
///
/// The row shows an optional icon, a title, an optional description and an
/// optional [`TraceStatus`]. A detail element is revealed by a disclosure that
/// the application owns: `open` says whether it is revealed, and `on_toggle`
/// receives the requested state when the header is clicked or activated with
/// Enter or Space.
///
/// Give the row an [`id`](Self::id) to make its header a keyboard focus stop
/// and to give its accessibility nodes a stable identity.
#[derive(IntoElement)]
pub struct Trace {
    id: Option<ElementId>,
    style: StyleRefinement,
    icon: Option<IconName>,
    title: SharedString,
    description: Option<SharedString>,
    status: Option<TraceStatus>,
    detail: Option<AnyElement>,
    open: bool,
    on_toggle: Option<Box<dyn Fn(bool, &mut Window, &mut App)>>,
    size: Size,
}

impl Trace {
    /// Create an empty trace row.
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            icon: None,
            title: SharedString::default(),
            description: None,
            status: None,
            detail: None,
            open: false,
            on_toggle: None,
            size: Size::default(),
        }
    }

    /// Set a stable identity for the row and its accessibility nodes.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set the step's title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Set an optional second line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the step's status.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Set whether the detail is revealed.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Handle a request to change the revealed state.
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Set the content revealed by the disclosure.
    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_any_element());
        self
    }

    fn resolved_text_size(&self) -> gpui::Rems {
        match self.size {
            Size::XSmall => rems(0.75),
            Size::Small => rems(0.8125),
            Size::Large => rems(1.),
            _ => rems(0.875),
        }
    }
}

impl Default for Trace {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Sizable for Trace {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Trace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let text_size = self.resolved_text_size();
        let open = self.open;
        let has_detail = self.detail.is_some();
        let header_id = self
            .id
            .clone()
            .map(|id| ElementId::Name(format!("{id}-header").into()))
            .unwrap_or_else(|| ElementId::Name("trace-header".into()));

        let header_focus = self.id.clone().map(|id| {
            window
                .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        let focus_visible = has_detail
            && header_focus
                .as_ref()
                .is_some_and(|handle| is_focus_visible(handle, window));

        let title_id = self
            .id
            .clone()
            .map(|id| ElementId::Name(format!("{id}-title").into()));
        let title = match self.status {
            Some(TraceStatus::Running) if !cx.reduce_motion() => {
                let mut shimmer = ShimmerText::new(self.title.clone());
                if let Some(id) = title_id {
                    shimmer = shimmer.id(id);
                }
                shimmer.into_any_element()
            }
            _ => div().child(self.title.clone()).into_any_element(),
        };

        let status = self.status.map(|status| {
            let color = match status {
                TraceStatus::Running => theme.muted_foreground,
                TraceStatus::Done => theme.success,
                TraceStatus::Failed => theme.danger,
            };
            h_flex()
                .flex_none()
                .items_center()
                .gap_1()
                .text_size(text_size)
                .text_color(color)
                .when(cfg!(test), |this| {
                    this.debug_selector(|| "trace-status".into())
                })
                .child(if status == TraceStatus::Running {
                    Spinner::new().xsmall().into_any_element()
                } else {
                    Icon::new(status.icon()).xsmall().into_any_element()
                })
                .child(
                    div()
                        .when(cfg!(test), |this| {
                            this.debug_selector(|| "trace-status-label".into())
                        })
                        .child(status.label()),
                )
        });

        let on_toggle = self.on_toggle;
        let header = h_flex()
            .id(header_id)
            .flex_row_dir(cx)
            .items_start()
            .gap_2()
            .py_1()
            .w_full()
            .text_size(text_size)
            .line_height(relative(1.5))
            .when(has_detail, |this| {
                this.when_some(header_focus.clone(), |this, handle| {
                    this.track_focus(&handle.tab_index(0).tab_stop(true))
                        .role(Role::Button)
                        .aria_expanded(open)
                })
            })
            .when(has_detail, |this| {
                this.when_some(on_toggle, |this, on_toggle| {
                    this.on_click(move |_, window, cx| on_toggle(!open, window, cx))
                })
            })
            .when(focus_visible, |this| this.focus_ring_style(window, cx))
            .when(cfg!(test), |this| {
                this.debug_selector(|| "trace-header".into())
            })
            .when_some(self.icon, |this, icon| {
                this.child(
                    div()
                        .flex_none()
                        .when(cfg!(test), |this| {
                            this.debug_selector(|| "trace-icon".into())
                        })
                        .child(Icon::new(icon).xsmall().text_color(theme.muted_foreground)),
                )
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .when(cfg!(test), |this| {
                                this.debug_selector(|| "trace-title".into())
                            })
                            .font_medium()
                            .child(title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .when(cfg!(test), |this| {
                                    this.debug_selector(|| "trace-description".into())
                                })
                                .text_color(theme.muted_foreground)
                                .child(description),
                        )
                    }),
            )
            .children(status)
            .when(has_detail, |this| {
                this.child(
                    Icon::new(IconName::ChevronDown)
                        .xsmall()
                        .flex_none()
                        .text_color(theme.muted_foreground)
                        .rotate(percentage(if open { 0.5 } else { 0. })),
                )
            });

        let detail = self.detail.map(|detail| {
            crate::collapsible::Collapsible::new().open(open).content(
                div()
                    .ps(rems(1.5), cx)
                    .pb_2()
                    .when(cfg!(test), |this| {
                        this.debug_selector(|| "trace-detail".into())
                    })
                    .child(detail),
            )
        });

        v_flex()
            .w_full()
            .refine_style(&self.style)
            .child(header)
            .children(detail)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        Context, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
        VisualTestContext, px,
    };

    use super::*;

    struct Harness {
        open: bool,
        requested: Rc<Cell<Option<bool>>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let requested = self.requested.clone();
            Trace::new()
                .id("trace")
                .icon(IconName::Search)
                .title("Read the file")
                .description("src/main.rs")
                .status(TraceStatus::Done)
                .open(self.open)
                .on_toggle(move |open, _, _| requested.set(Some(open)))
                .detail(div().debug_selector(|| "trace-detail".into()).size(px(10.)))
        }
    }

    fn harness(
        cx: &mut TestAppContext,
        open: bool,
    ) -> (&mut VisualTestContext, Rc<Cell<Option<bool>>>) {
        cx.update(crate::init);
        let requested = Rc::new(Cell::new(None));
        let (_, cx) = cx.add_window_view({
            let requested = requested.clone();
            move |_, _| Harness { open, requested }
        });
        cx.update(|window, cx| crate::test_redraw(window, cx));
        (cx, requested)
    }

    fn press(cx: &mut VisualTestContext, key: &'static str) {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
    }

    /// Every part of the row is drawn: the icon, the title, the description and
    /// a status that pairs a glyph with a text label.
    #[gpui::test]
    fn a_trace_draws_its_parts_and_status_label(cx: &mut TestAppContext) {
        let (cx, _) = harness(cx, false);
        assert!(cx.debug_bounds("trace-header").is_some());
        assert!(cx.debug_bounds("trace-icon").is_some());
        assert!(cx.debug_bounds("trace-title").is_some());
        assert!(cx.debug_bounds("trace-description").is_some());
        assert!(cx.debug_bounds("trace-status").is_some());
        assert!(cx.debug_bounds("trace-status-label").is_some());
        assert!(
            cx.debug_bounds("trace-detail").is_none(),
            "a closed trace hides its detail"
        );
    }

    /// The header is a disclosure: a click asks the application for the other
    /// state, and the detail follows the state the application passes back.
    #[gpui::test]
    fn a_trace_discloses_its_detail_through_the_app_state(cx: &mut TestAppContext) {
        let (cx, requested) = harness(cx, false);
        let header = cx.debug_bounds("trace-header").expect("a header");
        cx.simulate_click(header.center(), Modifiers::default());
        assert_eq!(requested.get(), Some(true));

        let (cx, _) = harness(cx, true);
        assert!(
            cx.debug_bounds("trace-detail").is_some(),
            "an open trace reveals its detail"
        );
    }

    /// Tab reaches the header and Enter or Space activates it like a click.
    #[gpui::test]
    fn a_trace_header_is_a_keyboard_focus_stop(cx: &mut TestAppContext) {
        let (cx, requested) = harness(cx, false);
        cx.update(|window, cx| window.focus_next(cx));
        press(cx, "enter");
        assert_eq!(requested.get(), Some(true));

        requested.set(None);
        press(cx, "space");
        assert_eq!(requested.get(), Some(true));
    }

    /// The builder carries every option into the rendered row.
    #[gpui::test]
    fn test_trace_builder(cx: &mut TestAppContext) {
        struct BuilderHarness;
        impl Render for BuilderHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Trace::new()
                    .id("builder-trace")
                    .icon(IconName::Search)
                    .title("Searching")
                    .description("three files")
                    .status(TraceStatus::Running)
                    .open(true)
                    .small()
                    .on_toggle(|_, _, _| {})
                    .detail(div().debug_selector(|| "builder-detail".into()))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| BuilderHarness);
        cx.update(|window, cx| crate::test_redraw(window, cx));
        assert!(cx.debug_bounds("builder-detail").is_some());
        assert!(cx.debug_bounds("trace-status-label").is_some());
    }
}
