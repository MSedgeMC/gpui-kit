use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, prelude::FluentBuilder as _, rems,
};
use gpui_base::{AccordionTrigger, LogicalStyledExt as _, TestSupportExt as _};

use crate::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, ThemeStyled as _, h_flex,
    spinner::Spinner, styled::is_focus_visible, v_flex,
};

/// The state of the work a [`Trace`] reports.
///
/// A status is always drawn as a glyph together with a text label, so its
/// meaning does not depend on color alone. The enum is `#[non_exhaustive]`:
/// later states, such as cancelled work, can be added without a breaking
/// change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceStatus {
    /// Work in progress.
    Running,
    /// Work that finished successfully.
    Done,
    /// Work that failed.
    Failed,
}

impl TraceStatus {
    /// The short text label drawn beside the status glyph.
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Running => cx.theme().muted_foreground,
            Self::Done => cx.theme().success,
            Self::Failed => cx.theme().danger,
        }
    }

    fn indicator(self, cx: &App) -> AnyElement {
        match self {
            Self::Running => Spinner::new().xsmall().into_any_element(),
            Self::Done => Icon::new(IconName::CircleCheck)
                .xsmall()
                .text_color(cx.theme().success)
                .into_any_element(),
            Self::Failed => Icon::new(IconName::CircleX)
                .xsmall()
                .text_color(cx.theme().danger)
                .into_any_element(),
        }
    }
}

/// A compact row for one step of agent, tool or background work.
///
/// A trace shows an optional leading icon, a title, an optional description and
/// an optional [`TraceStatus`]. Give it a [`detail`](Self::detail) and an
/// [`on_open_change`](Self::on_open_change) handler to make the row an
/// expandable disclosure: the application owns the open state through
/// [`open`](Self::open), and the trigger is a keyboard focus stop that Enter
/// and Space activate.
///
/// Stack rows in a [`TraceGroup`] so consecutive steps share one spacing and
/// alignment.
#[derive(IntoElement)]
pub struct Trace {
    id: ElementId,
    style: StyleRefinement,
    icon: Option<Icon>,
    title: SharedString,
    description: Option<SharedString>,
    status: Option<TraceStatus>,
    detail: Option<AnyElement>,
    open: bool,
    on_open_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
}

impl Trace {
    /// Create a trace row with the given title.
    ///
    /// The title is also the default element identity. Give rows that can
    /// share a title a distinct [`id`](Self::id), or their interaction state
    /// collides.
    pub fn new(title: impl Into<SharedString>) -> Self {
        let title = title.into();
        Self {
            id: ElementId::Name(title.clone()),
            style: StyleRefinement::default(),
            icon: None,
            title,
            description: None,
            status: None,
            detail: None,
            open: false,
            on_open_change: None,
        }
    }

    /// Set a stable identity for the row and its disclosure trigger.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Set the leading icon that names the kind of work.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set secondary text after the title, such as a count or a duration.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the status of the work this row reports.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Set the detail revealed under the row while it is open.
    ///
    /// A detail alone is not interactive: pair it with
    /// [`on_open_change`](Self::on_open_change) so the row can toggle.
    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_any_element());
        self
    }

    /// Set the controlled open state of the row. The default is closed.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Handle a request to change the open state.
    ///
    /// The requested state is the opposite of the current one. The row stays
    /// as the application renders it; update the state and notify from here to
    /// actually open or close it.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    fn accessibility_label(&self) -> SharedString {
        let mut label = self.title.to_string();
        if let Some(description) = &self.description {
            label.push_str(", ");
            label.push_str(description);
        }
        if let Some(status) = self.status {
            label.push_str(", ");
            label.push_str(status.label());
        }
        label.into()
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Trace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = self.accessibility_label();
        let Trace {
            id,
            style,
            icon,
            title,
            description,
            status,
            detail,
            open,
            on_open_change,
        } = self;
        let interactive = detail.is_some() && on_open_change.is_some();
        let has_icon = icon.is_some();
        let detail_indent = if has_icon { rems(2.) } else { rems(0.5) };

        let line = h_flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap_2()
            .when_some(icon, |this, icon| {
                this.child(
                    icon.xsmall()
                        .flex_none()
                        .text_color(cx.theme().muted_foreground),
                )
            })
            .child(div().flex_1().min_w_0().truncate().child(title))
            .when_some(description, |this, description| {
                this.child(
                    div()
                        .flex_none()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(description),
                )
            })
            .when_some(status, |this, status| {
                this.child(
                    h_flex()
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .child(status.indicator(cx))
                        .child(
                            div()
                                .text_xs()
                                .text_color(status.color(cx))
                                .child(status.label()),
                        ),
                )
            })
            .when(interactive, |this| {
                this.child(
                    Icon::new(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .xsmall()
                    .flex_none()
                    .text_color(cx.theme().muted_foreground),
                )
            });

        let header: AnyElement = if interactive {
            let focus_handle = window
                .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let focus_visible = is_focus_visible(&focus_handle, window);
            let on_open_change = on_open_change.expect("interactive rows have a handler");
            let hover = cx.theme().accent;
            let active = cx.theme().accent.opacity(0.8);

            AccordionTrigger::new(id.clone())
                .open(open)
                .track_focus(&focus_handle.clone().tab_index(0).tab_stop(true))
                .aria_label(label)
                .w_full()
                .flex()
                .flex_row_dir(cx)
                .items_center()
                .px_2()
                .py_1()
                .rounded(cx.theme().radius)
                .hover(move |style| style.bg(hover))
                .active(move |style| style.bg(active))
                .on_change(move |open, _, window, cx| on_open_change(&open, window, cx))
                .when(focus_visible, |this| this.focus_ring_style(window, cx))
                .child(line)
                .into_any_element()
        } else {
            div()
                .id(id.clone())
                .test_support()
                .role(Role::Label)
                .aria_label(label)
                .w_full()
                .px_2()
                .py_1()
                .child(line)
                .into_any_element()
        };

        v_flex()
            .w_full()
            .child(header)
            .when_some(detail.filter(|_| open), |this, detail| {
                this.child(
                    div()
                        .id(ElementId::NamedChild(Arc::new(id), "detail".into()))
                        .test_support()
                        .role(Role::Region)
                        .pl(detail_indent)
                        .pr_2()
                        .pb_1()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(detail),
                )
            })
            .refine_style(&style)
    }
}

/// A vertical stack of [`Trace`] rows.
///
/// The group gives consecutive steps one gap and one width, so rows line up
/// regardless of their content.
#[derive(IntoElement, Default)]
pub struct TraceGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TraceGroup {
    /// Create an empty trace group.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for TraceGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TraceGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TraceGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_1()
            .children(self.children)
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{
        Context, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
        VisualTestContext, div, px, size,
    };
    use gpui_base::test_support::{self, ElementSnapshot};

    use super::*;

    struct TraceHarness {
        open: bool,
        changes: Rc<Cell<usize>>,
    }

    impl Render for TraceHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            TraceGroup::new().child(
                Trace::new("Ran node --version")
                    .id("trace")
                    .status(TraceStatus::Done)
                    .detail(
                        div()
                            .debug_selector(|| "trace-detail".into())
                            .child("v24.18.0"),
                    )
                    .open(self.open)
                    .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                        this.open = *open;
                        changes.set(changes.get() + 1);
                        cx.notify();
                    })),
            )
        }
    }

    fn open_harness(
        cx: &mut TestAppContext,
        open: bool,
    ) -> (Rc<Cell<usize>>, &mut VisualTestContext) {
        cx.update(crate::init);
        let changes = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view({
            let changes = changes.clone();
            move |_, _| TraceHarness { open, changes }
        });
        cx.simulate_resize(size(px(400.), px(200.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        (changes, cx)
    }

    /// Press and release `key` on the focused element. `simulate_event` sends
    /// one platform event, and a button-like element activates on the release.
    fn press(cx: &mut VisualTestContext, key: &'static str) {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
    }

    fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
        cx.update(|window, _| {
            test_support::find(window, &[], &ElementId::from(id)).expect("the trace row is painted")
        })
    }

    /// A row with a detail is a button: it reports whether it is open, is
    /// named in one sentence, and only mounts its detail while open.
    #[gpui::test]
    fn a_collapsible_trace_is_a_button_that_reports_its_open_state(cx: &mut TestAppContext) {
        let (changes, cx) = open_harness(cx, false);

        let row = element(cx, "trace");
        assert_eq!(row.role(), Some(Role::Button));
        assert_eq!(row.expanded(), Some(false));
        assert_eq!(row.label(), Some("Ran node --version, Done"));
        assert!(cx.debug_bounds("trace-detail").is_none());

        cx.simulate_click(row.bounds().center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert_eq!(changes.get(), 1);
        assert_eq!(element(cx, "trace").expanded(), Some(true));
        assert!(cx.debug_bounds("trace-detail").is_some());

        let position = element(cx, "trace").bounds().center();
        cx.simulate_click(position, Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert_eq!(changes.get(), 2);
        assert_eq!(element(cx, "trace").expanded(), Some(false));
        assert!(cx.debug_bounds("trace-detail").is_none());
    }

    /// The trigger is one keyboard focus stop, and Enter and Space request the
    /// opposite of the current state exactly once each.
    #[gpui::test]
    fn a_collapsible_trace_toggles_from_the_keyboard(cx: &mut TestAppContext) {
        let (changes, cx) = open_harness(cx, false);

        cx.update(|window, cx| window.focus_next(cx));
        cx.update(|window, cx| {
            assert!(window.focused(cx).is_some());
            // The focused element binds Enter/Space while it is painted, so
            // draw the frame after the focus change before sending keys.
            window.draw(cx).clear(cx);
        });

        press(cx, "enter");
        press(cx, "space");

        assert_eq!(changes.get(), 2);
    }

    /// A row without a detail reads as one plain sentence instead of a button.
    #[gpui::test]
    fn a_plain_trace_row_names_its_text_for_assistive_technology(cx: &mut TestAppContext) {
        struct PlainHarness;

        impl Render for PlainHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Trace::new("Ran pnpm install")
                    .id("plain")
                    .description("14s")
                    .status(TraceStatus::Done)
            }
        }

        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| PlainHarness);
        cx.simulate_resize(size(px(400.), px(200.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let row = element(cx, "plain");
        assert_eq!(row.role(), Some(Role::Label));
        assert_eq!(row.label(), Some("Ran pnpm install, 14s, Done"));
        assert_eq!(row.expanded(), None);
    }

    /// Consecutive rows stack with the group gap between them.
    #[gpui::test]
    fn a_trace_group_stacks_rows_with_one_gap(cx: &mut TestAppContext) {
        struct GroupHarness;

        impl Render for GroupHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                TraceGroup::new()
                    .child(Trace::new("First").id("first"))
                    .child(Trace::new("Second").id("second"))
            }
        }

        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| GroupHarness);
        cx.simulate_resize(size(px(400.), px(200.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let first = element(cx, "first").bounds();
        let second = element(cx, "second").bounds();
        assert!(
            second.origin.y > first.origin.y + first.size.height,
            "rows must not overlap: {first:?} then {second:?}"
        );
    }

    #[test]
    fn every_status_has_a_distinct_text_label() {
        assert_eq!(TraceStatus::Running.label(), "Running");
        assert_eq!(TraceStatus::Done.label(), "Done");
        assert_eq!(TraceStatus::Failed.label(), "Failed");
    }
}
