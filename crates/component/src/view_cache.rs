//! Regression coverage for views cached inside deferred draws.
//!
//! A cached view drawn inside a `deferred(..)` element reused prepaint and
//! paint ranges recorded in an older frame: deferred draws are prepainted
//! after the deferring view's refreshing scope has ended, so the cached
//! child never learned that its parent had been rebuilt. See
//! longbridge/gpui-kit#4350 and zed-industries/zed#67834.

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, StyleRefinement,
        Styled as _, TestAppContext, VisualTestContext, Window, anchored, deferred, div, px,
    };

    struct DeferredChild {
        renders: Rc<Cell<usize>>,
    }

    impl Render for DeferredChild {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.renders.set(self.renders.get() + 1);
            div().size(px(100.)).child("child")
        }
    }

    /// A cached view that draws `child`, itself cached, in a popover.
    struct DeferredParent {
        child: Entity<DeferredChild>,
    }

    impl Render for DeferredParent {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(deferred(
                anchored().child(
                    div().size(px(100.)).child(
                        self.child
                            .clone()
                            .cached(StyleRefinement::default().size_full()),
                    ),
                ),
            ))
        }
    }

    struct DeferredRoot {
        parent: Entity<DeferredParent>,
        child: Entity<DeferredChild>,
        parent_cached: bool,
        ticks: usize,
    }

    impl Render for DeferredRoot {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = if self.parent_cached {
                self.parent
                    .clone()
                    .cached(StyleRefinement::default().size_full())
                    .into_any_element()
            } else {
                div()
                    .size_full()
                    .child(deferred(
                        anchored().child(
                            div().size(px(100.)).child(
                                self.child
                                    .clone()
                                    .cached(StyleRefinement::default().size_full()),
                            ),
                        ),
                    ))
                    .into_any_element()
            };
            div()
                .size_full()
                .child(format!("tick {}", self.ticks))
                .child(content)
        }
    }

    /// #4350: a cached view drawn in a deferred element of a cached parent is
    /// built again with its parent, as it would be outside a deferred draw.
    /// Without that, it replays ranges recorded before the parent was last
    /// reused and panics in `LineLayoutCache::reuse_layouts` or `Scene::replay`.
    #[gpui::test]
    fn cached_view_in_deferred_draw_rebuilds_with_reused_parent(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let renders = Rc::new(Cell::new(0));
        let (root, cx) = cx.add_window_view(|_, cx| {
            let child = cx.new(|_| DeferredChild {
                renders: renders.clone(),
            });
            let parent = cx.new(|_| DeferredParent {
                child: child.clone(),
            });
            DeferredRoot {
                parent,
                child,
                parent_cached: true,
                ticks: 0,
            }
        });
        let (parent, child) = cx.update(|_, cx| {
            let root = root.read(cx);
            (root.parent.clone(), root.child.clone())
        });
        let draw = |cx: &mut VisualTestContext| cx.update(|window, cx| window.draw(cx).clear(cx));
        let tick = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| {
                root.update(cx, |root, cx| {
                    root.ticks += 1;
                    cx.notify();
                })
            });
            draw(cx);
        };
        draw(cx);

        for round in 0..3 {
            // The parent, and with it its deferred draw, is reused.
            tick(cx);
            let before = renders.get();
            cx.update(|_, cx| parent.update(cx, |_, cx| cx.notify()));
            draw(cx);
            assert_eq!(
                renders.get(),
                before + 1,
                "round {round}: the child is built again with its parent"
            );

            tick(cx);
            let before = renders.get();
            cx.update(|_, cx| child.update(cx, |_, cx| cx.notify()));
            draw(cx);
            assert_eq!(
                renders.get(),
                before + 1,
                "round {round}: the child changed"
            );
        }

        // Deferred under a view that is not cached, the child keeps its cache.
        cx.update(|_, cx| {
            root.update(cx, |root, cx| {
                root.parent_cached = false;
                cx.notify();
            })
        });
        draw(cx);
        let before = renders.get();
        for _ in 0..3 {
            tick(cx);
        }
        assert_eq!(renders.get(), before, "an unchanged child reuses its cache");
    }
}
