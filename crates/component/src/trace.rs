use std::{rc::Rc, sync::Arc};

use gpui_base::LogicalStyledExt as _;

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    relative, rems,
};

use crate::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    spinner::Spinner,
    v_flex,
};

/// The outcome shown by a [`Trace`] step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    /// The short label announced beside the status glyph.
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Running => cx.theme().info,
            Self::Done => cx.theme().success,
            Self::Failed => cx.theme().danger,
        }
    }
}

/// One step in an agent or tool run.
///
/// `Trace` is a controlled display row. The application owns the disclosure
/// state and receives the requested next value from [`Trace::on_open_change`];
/// the row never opens or closes itself. Stack consecutive rows in a
/// `v_flex().gap_2()` to form a trace.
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
    on_open_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl Trace {
    /// Create a trace step with a stable id and title.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            icon: None,
            title: title.into(),
            description: None,
            status: None,
            detail: None,
            open: false,
            on_open_change: None,
        }
    }

    /// Set the leading icon.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set the supporting description under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the step status.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Set the detail revealed by the disclosure.
    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_any_element());
        self
    }

    /// Set whether the detail is open.
    ///
    /// This is the application-owned value; pair it with
    /// [`Self::on_open_change`] to handle the disclosure request.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Handle a request to change the open state.
    ///
    /// The callback receives the requested value. The row stays closed until
    /// the application stores it and renders again.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Trace {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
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
        let has_leading_icon = icon.is_some();
        let has_detail = detail.is_some();
        let colors = cx.theme().semantic_tokens().colors;
        let disclosure_id = ElementId::NamedChild(Arc::new(id.clone()), "disclosure".into());

        let disclosure = on_open_change.map(|handler| {
            Button::new(disclosure_id)
                .ghost()
                .xsmall()
                .icon(if open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .accessibility_label(if open { "Hide details" } else { "Show details" })
                .aria_expanded(open)
                .on_click(move |_, window, cx| handler(!open, window, cx))
        });

        let header = h_flex()
            .w_full()
            .min_w_0()
            .items_start()
            .gap_2()
            .when_some(icon, |this, icon| {
                this.child(div().flex_none().h_5().flex().items_center().child(icon))
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(title),
                    )
                    .when_some(description, |this, description| {
                        this.child(
                            div()
                                .text_xs()
                                .line_height(relative(1.4))
                                .text_color(colors.muted_foreground)
                                .child(description),
                        )
                    }),
            )
            .when_some(status, |this, status| this.child(render_status(status, cx)))
            .when(has_detail, |this| {
                this.when_some(disclosure, |this, button| this.child(button))
            });

        v_flex()
            .id(id)
            .w_full()
            .gap_1()
            .refine_style(&style)
            .child(header)
            .when(open, |this| {
                this.when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .when(has_leading_icon, |this| this.ms(rems(1.5), cx))
                            .mt_1()
                            .text_sm()
                            .child(detail),
                    )
                })
            })
    }
}

fn render_status(status: TraceStatus, cx: &App) -> AnyElement {
    let color = status.color(cx);
    h_flex()
        .flex_none()
        .items_center()
        .gap_1()
        .text_xs()
        .text_color(color)
        .child(match status {
            TraceStatus::Running => Spinner::new().xsmall().color(color).into_any_element(),
            TraceStatus::Done => Icon::new(IconName::CircleCheck).xsmall().into_any_element(),
            TraceStatus::Failed => Icon::new(IconName::CircleX).xsmall().into_any_element(),
        })
        .child(status.label())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
        sync::Arc,
    };

    use gpui::{
        Context, ElementId, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
        Window, div,
    };

    use super::*;

    #[test]
    fn trace_builder_holds_status_and_controlled_detail() {
        let trace = Trace::new("step", "Run command")
            .icon(IconName::Info)
            .description("cargo test")
            .status(TraceStatus::Failed)
            .detail(div())
            .open(true)
            .on_open_change(|_, _, _| {});

        assert_eq!(trace.title.as_ref(), "Run command");
        assert_eq!(trace.description.as_deref(), Some("cargo test"));
        assert_eq!(trace.status, Some(TraceStatus::Failed));
        assert!(trace.detail.is_some());
        assert!(trace.open);
        assert!(trace.on_open_change.is_some());
    }

    #[test]
    fn trace_status_labels_are_explicit() {
        assert_eq!(TraceStatus::Running.label(), "Running");
        assert_eq!(TraceStatus::Done.label(), "Done");
        assert_eq!(TraceStatus::Failed.label(), "Failed");
    }

    struct TraceHarness {
        open: Rc<Cell<bool>>,
        requested: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for TraceHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let open = self.open.get();
            let next = self.open.clone();
            let requested = self.requested.clone();
            div().tab_group().child(
                Trace::new("trace-step", "Read a file")
                    .description("src/main.rs")
                    .status(TraceStatus::Running)
                    .open(open)
                    .detail(
                        div()
                            .debug_selector(|| "trace-detail".into())
                            .child("Detail"),
                    )
                    .on_open_change(move |open, _, _| {
                        next.set(open);
                        requested.borrow_mut().push(open);
                    }),
            )
        }
    }

    #[gpui::test]
    fn trace_disclosure_requests_the_next_open_state(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let open = Rc::new(Cell::new(false));
        let requested = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view({
            let open = open.clone();
            let requested = requested.clone();
            move |_, _| TraceHarness { open, requested }
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let disclosure_id =
            ElementId::NamedChild(Arc::new(ElementId::from("trace-step")), "disclosure".into());
        let disclosure = cx
            .update(|window, _| gpui_base::test_support::find(window, &[], &disclosure_id))
            .expect("the disclosure is painted");
        assert_eq!(disclosure.expanded(), Some(false));
        assert_eq!(disclosure.label(), Some("Show details"));
        assert!(cx.debug_bounds("trace-detail").is_none());

        cx.simulate_click(disclosure.bounds().center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert_eq!(requested.borrow().as_slice(), [true]);
        let disclosure = cx
            .update(|window, _| gpui_base::test_support::find(window, &[], &disclosure_id))
            .expect("the disclosure is painted after the request");
        assert_eq!(disclosure.expanded(), Some(true));
        assert_eq!(disclosure.label(), Some("Hide details"));
        assert!(cx.debug_bounds("trace-detail").is_some());
    }

    #[gpui::test]
    fn trace_disclosure_activates_from_keyboard(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let open = Rc::new(Cell::new(false));
        let requested = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view({
            let open = open.clone();
            let requested = requested.clone();
            move |_, _| TraceHarness { open, requested }
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // Make the keyboard the last input, then move focus the way Tab does.
        // The harness is a tab group so the disclosure is a reachable stop.
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| {
            window.focus_next(cx);
            assert!(window.focused(cx).is_some(), "the disclosure takes focus");
        });

        for key in ["enter", "space"] {
            let keystroke = Keystroke::parse(key).unwrap();
            cx.simulate_event(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            });
            cx.simulate_event(KeyUpEvent { keystroke });
            cx.update(|window, cx| window.draw(cx).clear(cx));
        }

        assert_eq!(requested.borrow().as_slice(), [true, false]);
    }
}
