use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use rust_i18n::t;

use crate::{
    ActiveTheme as _, Icon, IconName, Sizable as _, Size, StyledExt as _, collapsible::Collapsible,
    h_flex, spinner::Spinner, v_flex,
};

/// The outcome of one step in a [`Trace`].
///
/// A status is drawn as a glyph and a text label together, so its meaning never
/// depends on color alone. The enum is non-exhaustive: a later release can add
/// states such as a cancelled step without breaking a match in an application.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceStatus {
    /// The step is still running.
    Running,
    /// The step finished successfully.
    #[default]
    Done,
    /// The step failed.
    Failed,
}

impl TraceStatus {
    /// The label shown beside the status glyph, in the current locale.
    pub fn label(self) -> SharedString {
        match self {
            Self::Running => t!("Trace.Running").into(),
            Self::Done => t!("Trace.Done").into(),
            Self::Failed => t!("Trace.Failed").into(),
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Running => IconName::LoaderCircle,
            Self::Done => IconName::CircleCheck,
            Self::Failed => IconName::CircleX,
        }
    }

    fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Running | Self::Done => cx.theme().muted_foreground,
            Self::Failed => cx.theme().danger,
        }
    }
}

/// A compact row for one step of an agent run.
///
/// The row shows a leading icon, a title, an optional description and an
/// optional [`TraceStatus`]. When it has detail content the row becomes a
/// disclosure: the application owns the open state, receives
/// [`Trace::on_toggle`] when the row is activated, and renders the row again
/// with the new [`Trace::open`] value. The row is reachable with Tab and
/// activates with Enter or Space.
#[derive(IntoElement)]
pub struct Trace {
    id: Option<ElementId>,
    style: StyleRefinement,
    icon: Option<AnyElement>,
    title: SharedString,
    description: Option<SharedString>,
    status: Option<TraceStatus>,
    status_label: Option<SharedString>,
    detail: Option<AnyElement>,
    open: bool,
    on_toggle: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Trace {
    /// Create a trace row for one step.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            icon: None,
            title: title.into(),
            description: None,
            status: None,
            status_label: None,
            detail: None,
            open: false,
            on_toggle: None,
        }
    }

    /// Set a stable identity for the row.
    ///
    /// The identity keys the disclosure and its reveal, and defaults to the
    /// title.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the leading icon.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Set the description shown under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the step status.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Replace the status label with application text.
    ///
    /// The default label comes from [`TraceStatus::label`].
    pub fn status_label(mut self, label: impl Into<SharedString>) -> Self {
        self.status_label = Some(label.into());
        self
    }

    /// Set the detail content revealed by the disclosure.
    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_any_element());
        self
    }

    /// Set whether the detail is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the row is clicked, or activated with Enter or Space.
    ///
    /// The application flips its own open state and renders the row again
    /// with the new [`Trace::open`] value.
    pub fn on_toggle(mut self, on_toggle: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(on_toggle));
        self
    }

    fn render_status(status: TraceStatus, label: Option<SharedString>, cx: &App) -> AnyElement {
        let label = label.unwrap_or_else(|| status.label());
        h_flex()
            .flex_none()
            .items_center()
            .gap_1()
            .text_xs()
            .text_color(status.color(cx))
            .child(if status == TraceStatus::Running {
                Spinner::new().with_size(Size::XSmall).into_any_element()
            } else {
                Icon::new(status.icon()).xsmall().into_any_element()
            })
            .child(label)
            .into_any_element()
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Trace {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Trace {
            id,
            style,
            icon,
            title,
            description,
            status,
            status_label,
            detail,
            open,
            on_toggle,
        } = self;

        let toggle_id = id.unwrap_or_else(|| ElementId::from(title.to_string()));
        let has_icon = icon.is_some();
        let has_detail = detail.is_some();
        let interactive = has_detail && on_toggle.is_some();

        let header = h_flex()
            .w_full()
            .min_w_0()
            .items_start()
            .gap_2()
            .when_some(icon, |this, icon| this.child(div().flex_none().child(icon)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(div().text_sm().font_medium().child(title.clone()))
                    .when_some(description, |this, description| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(description),
                        )
                    }),
            )
            .when_some(status, |this, status| {
                this.child(Self::render_status(status, status_label, cx))
            })
            .when(has_detail, |this| {
                this.child(
                    Icon::new(if open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .xsmall()
                    .text_color(cx.theme().muted_foreground),
                )
            });

        let row: AnyElement = if has_detail {
            let on_toggle = on_toggle.clone();
            gpui_base::Button::new(toggle_id.clone())
                .tab_stop(interactive)
                .focusable(interactive)
                .accessibility_label(if open {
                    t!("Trace.HideDetails")
                } else {
                    t!("Trace.ShowDetails")
                })
                .on_click(move |_, window, cx| {
                    if let Some(on_toggle) = &on_toggle {
                        on_toggle(window, cx);
                    }
                })
                .child(header)
                .into_any_element()
        } else {
            header.into_any_element()
        };

        let mut container = v_flex().w_full().refine_style(&style).child(row);

        if let Some(detail) = detail {
            container = container.child(
                Collapsible::new().open(open).content(
                    div()
                        .pt_1()
                        .pl(px(if has_icon { 24. } else { 0. }))
                        .child(detail),
                ),
            );
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trace_builder() {
        let trace = Trace::new("Read file")
            .id("trace-step-1")
            .icon(Icon::new(IconName::Loader))
            .description("src/main.rs")
            .status(TraceStatus::Running)
            .status_label("Working")
            .detail("two files changed")
            .open(true)
            .on_toggle(|_, _| {});

        assert_eq!(trace.id, Some(ElementId::from("trace-step-1")));
        assert_eq!(trace.title, SharedString::from("Read file"));
        assert_eq!(trace.description, Some(SharedString::from("src/main.rs")));
        assert_eq!(trace.status, Some(TraceStatus::Running));
        assert_eq!(trace.status_label, Some(SharedString::from("Working")));
        assert!(trace.icon.is_some());
        assert!(trace.detail.is_some());
        assert!(trace.open);
        assert!(trace.on_toggle.is_some());

        let empty = Trace::new("Step");
        assert!(empty.id.is_none());
        assert!(empty.icon.is_none());
        assert!(empty.description.is_none());
        assert_eq!(empty.status, None);
        assert_eq!(empty.status_label, None);
        assert!(empty.detail.is_none());
        assert!(!empty.open);
        assert!(empty.on_toggle.is_none());
    }

    #[test]
    fn test_trace_status_presentation() {
        assert_eq!(TraceStatus::default(), TraceStatus::Done);
        assert!(matches!(
            TraceStatus::Running.icon(),
            IconName::LoaderCircle
        ));
        assert!(matches!(TraceStatus::Done.icon(), IconName::CircleCheck));
        assert!(matches!(TraceStatus::Failed.icon(), IconName::CircleX));

        let labels =
            [TraceStatus::Running, TraceStatus::Done, TraceStatus::Failed].map(TraceStatus::label);
        for label in &labels {
            assert!(!label.is_empty());
        }
        assert_ne!(labels[0], labels[1]);
        assert_ne!(labels[1], labels[2]);
    }
}
