//! Element Plus `2.14.10` layout containers (`Basic`): `Container`, `Header`, `Aside`, `Main`,
//! and `Footer`.
//!
//! Mirrors `.ref/element-plus/packages/components/container/` and
//! `.ref/element-plus/packages/theme-chalk/src/{container,header,aside,main,footer}.scss`
//! plus default CSS variables from `common/var.scss`.

use rune::{Color, El, ScrollSpec, col, row};

use ep_primitives::context::UiCtx;

/// Default height of [`Header`] (`--el-header-height: 60px`).
pub const DEFAULT_HEADER_HEIGHT: f32 = 60.0;
/// Default horizontal padding of [`Header`] (`--el-header-padding: 0 20px`).
pub const DEFAULT_HEADER_PX: f32 = 20.0;
/// Default width of [`Aside`] (`--el-aside-width: 300px`).
pub const DEFAULT_ASIDE_WIDTH: f32 = 300.0;
/// Default padding of [`Main`] (`--el-main-padding: 20px`).
pub const DEFAULT_MAIN_PADDING: f32 = 20.0;
/// Default height of [`Footer`] (`--el-footer-height: 60px`).
pub const DEFAULT_FOOTER_HEIGHT: f32 = 60.0;
/// Default horizontal padding of [`Footer`] (`--el-footer-padding: 0 20px`).
pub const DEFAULT_FOOTER_PX: f32 = 20.0;

/// Layout direction for [`Container`] matching Element Plus `ContainerProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContainerDirection {
    /// Arrange children side-by-side (`flex-direction: row`).
    #[default]
    Horizontal,
    /// Stack children top-to-bottom (`flex-direction: column`).
    Vertical,
}

enum ContainerChild {
    Header(Header),
    Aside(Aside),
    Main(Main),
    Footer(Footer),
    Container(Container),
    El(El),
}

/// Element Plus `Container` layout builder (`<el-container>`).
///
/// When [`Self::direction`] is omitted, direction resolves to [`ContainerDirection::Vertical`]
/// if any child is added via [`Self::header`] / [`Self::footer`] (or [`Self::auto_vertical`] is
/// enabled), matching Element Plus `container.vue`.
pub struct Container {
    key: Option<String>,
    direction: Option<ContainerDirection>,
    auto_vertical: bool,
    has_header_or_footer: bool,
    bg: Option<Color>,
    width: Option<f32>,
    height: Option<f32>,
    w_full: bool,
    h_full: bool,
    grow: Option<f32>,
    children: Vec<ContainerChild>,
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

impl Container {
    /// Creates an empty [`Container`] with automatic direction detection.
    pub fn new() -> Self {
        Self {
            key: None,
            direction: None,
            auto_vertical: false,
            has_header_or_footer: false,
            bg: None,
            width: None,
            height: None,
            w_full: true,
            h_full: false,
            grow: None,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Explicitly sets the flex layout direction, overriding automatic `Header`/`Footer` detection.
    pub fn direction(mut self, direction: ContainerDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// Marks whether pre-built [`El`] children should trigger vertical stacking when
    /// [`Self::direction`] is not explicitly set.
    ///
    /// Typed [`Self::header`] and [`Self::footer`] calls set this automatically.
    pub fn auto_vertical(mut self, vertical: bool) -> Self {
        self.auto_vertical = vertical;
        self
    }

    /// Sets an optional background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets an explicit width in logical pixels (disables default `w_full`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self.w_full = false;
        self
    }

    /// Sets an explicit height in logical pixels.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Stretches the container to fill the parent width (`100%`).
    pub fn w_full(mut self) -> Self {
        self.w_full = true;
        self.width = None;
        self
    }

    /// Stretches the container to fill the parent height (`100%`).
    pub fn h_full(mut self) -> Self {
        self.h_full = true;
        self
    }

    /// Sets an explicit flex-grow factor inside its parent flex container.
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = Some(grow.max(0.0));
        self
    }

    /// Appends a [`Header`] region and marks this container for automatic vertical layout.
    pub fn header(mut self, header: Header) -> Self {
        self.has_header_or_footer = true;
        self.children.push(ContainerChild::Header(header));
        self
    }

    /// Appends an [`Aside`] region.
    pub fn aside(mut self, aside: Aside) -> Self {
        self.children.push(ContainerChild::Aside(aside));
        self
    }

    /// Appends a [`Main`] region.
    pub fn main(mut self, main: Main) -> Self {
        self.children.push(ContainerChild::Main(main));
        self
    }

    /// Appends a [`Footer`] region and marks this container for automatic vertical layout.
    pub fn footer(mut self, footer: Footer) -> Self {
        self.has_header_or_footer = true;
        self.children.push(ContainerChild::Footer(footer));
        self
    }

    /// Appends a nested [`Container`] region.
    pub fn container(mut self, nested: Container) -> Self {
        self.children.push(ContainerChild::Container(nested));
        self
    }

    /// Appends a pre-built child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(ContainerChild::El(child));
        self
    }

    /// Appends multiple pre-built child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children
            .extend(children.into_iter().map(ContainerChild::El));
        self
    }

    /// Returns `true` when this container resolves to vertical (`column`) layout.
    pub fn is_vertical(&self) -> bool {
        match self.direction {
            Some(ContainerDirection::Vertical) => true,
            Some(ContainerDirection::Horizontal) => false,
            None => self.has_header_or_footer || self.auto_vertical,
        }
    }

    /// Builds the container element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, false, false, false)
    }

    fn build_inner(
        self,
        cx: &UiCtx,
        nested: bool,
        parent_vertical: bool,
        parent_bounded_h: bool,
    ) -> El {
        let is_vertical = self.is_vertical();
        let has_bounded_height = self.height.is_some()
            || self.h_full
            || (parent_vertical && self.grow.is_some())
            || (nested && !parent_vertical && parent_bounded_h);

        let mut root = if is_vertical { col() } else { row() };
        root = root.min_w(0.0).min_h(0.0);

        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(bg) = self.bg {
            root = root.fill(bg);
        }

        if let Some(w) = self.width {
            root = root.w(w);
        } else if nested && !parent_vertical {
            // Inside a horizontal parent container, take remaining width without forcing 100%.
            if self.grow.is_none() {
                root = root.grow(1.0);
            }
        } else if self.w_full {
            root = root.w_full();
        }

        if let Some(h) = self.height {
            root = root.h(h);
        } else if self.h_full {
            root = root.h_full();
        }

        if let Some(g) = self.grow {
            root = root.grow(g);
        }

        let built_children = self
            .children
            .into_iter()
            .map(|item| match item {
                ContainerChild::Header(header) => header.build_inner(cx, is_vertical),
                ContainerChild::Aside(aside) => aside.build(cx),
                ContainerChild::Main(main) => {
                    let grow_main = !is_vertical || has_bounded_height;
                    main.build_inner(cx, grow_main, is_vertical)
                }
                ContainerChild::Footer(footer) => footer.build_inner(cx, is_vertical),
                ContainerChild::Container(mut child_container) => {
                    if is_vertical
                        && has_bounded_height
                        && child_container.grow.is_none()
                        && child_container.height.is_none()
                    {
                        child_container.grow = Some(1.0);
                    }
                    child_container.build_inner(cx, true, is_vertical, has_bounded_height)
                }
                ContainerChild::El(el) => el,
            })
            .collect::<Vec<_>>();

        root.children(built_children)
    }
}

/// Element Plus `Header` layout region (`<el-header>`).
///
/// Defaults match `var.scss`: `height = 60px`, horizontal padding `px = 20px`, `flex-shrink = 0`.
pub struct Header {
    key: Option<String>,
    height: f32,
    px: f32,
    bg: Option<Color>,
    center: bool,
    children: Vec<El>,
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl Header {
    /// Creates a [`Header`] with Element Plus default `height = 60.0` and `px = 20.0`.
    pub fn new() -> Self {
        Self {
            key: None,
            height: DEFAULT_HEADER_HEIGHT,
            px: DEFAULT_HEADER_PX,
            bg: None,
            center: false,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the header height in logical pixels (default `60.0`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(0.0);
        self
    }

    /// Sets left and right padding in logical pixels (default `20.0`).
    pub fn px(mut self, px: f32) -> Self {
        self.px = px.max(0.0);
        self
    }

    /// Sets the background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Centers child elements on both axes (handy for demo/banner layouts).
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the header element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, true)
    }

    fn build_inner(self, cx: &UiCtx, parent_vertical: bool) -> El {
        let _ = cx.theme();
        let mut el = col()
            .role("banner")
            .h(self.height)
            .px(self.px)
            .shrink_by(0.0)
            .min_w(0.0);
        if parent_vertical {
            el = el.w_full();
        }
        if self.center {
            el = el.center();
        }
        if let Some(bg) = self.bg {
            el = el.fill(bg);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el.children(self.children)
    }
}

/// Element Plus `Aside` layout region (`<el-aside>`).
///
/// Defaults match `aside.scss`: `width = 300px`, `flex-shrink = 0`.
pub struct Aside {
    key: Option<String>,
    width: f32,
    bg: Option<Color>,
    scrollable: bool,
    center: bool,
    children: Vec<El>,
}

impl Default for Aside {
    fn default() -> Self {
        Self::new()
    }
}

impl Aside {
    /// Creates an [`Aside`] with Element Plus default `width = 300.0`.
    pub fn new() -> Self {
        Self {
            key: None,
            width: DEFAULT_ASIDE_WIDTH,
            bg: None,
            scrollable: false,
            center: false,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the sidebar width in logical pixels (default `300.0`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(0.0);
        self
    }

    /// Sets the background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Enables vertical scrolling inside a height-bounded parent (`overflow: auto`).
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Centers child elements on both axes.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the aside element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let _ = cx.theme();
        let mut el = col()
            .role("complementary")
            .w(self.width)
            .shrink_by(0.0)
            .min_h(0.0);
        if self.scrollable {
            el = el.scroll(ScrollSpec::default());
        }
        if self.center {
            el = el.center();
        }
        if let Some(bg) = self.bg {
            el = el.fill(bg);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el.children(self.children)
    }
}

/// Element Plus `Main` layout region (`<el-main>`).
///
/// Defaults match `var.scss` & `main.scss`: `padding = 20px`, flexible main area (`flex: 1`).
/// When placed inside a horizontal [`Container`] or a height-bounded vertical [`Container`],
/// [`Main`] automatically expands to fill remaining space unless [`Self::height`] or
/// [`Self::grow`] is explicitly specified.
pub struct Main {
    key: Option<String>,
    padding: f32,
    height: Option<f32>,
    grow: Option<f32>,
    bg: Option<Color>,
    scrollable: bool,
    center: bool,
    children: Vec<El>,
}

impl Default for Main {
    fn default() -> Self {
        Self::new()
    }
}

impl Main {
    /// Creates a [`Main`] region with Element Plus default `padding = 20.0`.
    pub fn new() -> Self {
        Self {
            key: None,
            padding: DEFAULT_MAIN_PADDING,
            height: None,
            grow: None,
            bg: None,
            scrollable: false,
            center: false,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets uniform inner padding in logical pixels (default `20.0`).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// Sets an explicit height in logical pixels (useful for auto-height preview cards).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Explicitly overrides the flex-grow factor.
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = Some(grow.max(0.0));
        self
    }

    /// Sets the background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Enables vertical scrolling inside a height-bounded parent (`overflow: auto`).
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Centers child elements on both axes.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the main element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, false, true)
    }

    fn build_inner(self, cx: &UiCtx, grow_main: bool, parent_vertical: bool) -> El {
        let _ = cx.theme();
        let mut el = col()
            .role("main")
            .padding(self.padding)
            .min_w(0.0)
            .min_h(0.0);

        if let Some(h) = self.height {
            el = el.h(h);
        }
        if parent_vertical && self.grow.is_none() {
            el = el.w_full();
        }

        if let Some(g) = self.grow {
            el = el.grow(g);
        } else if grow_main {
            // In a horizontal parent always grow along X (even if an explicit height is set);
            // in a vertical parent only grow along Y when no fixed height overrides flex-basis.
            if !parent_vertical || self.height.is_none() {
                el = el.grow(1.0);
            }
        }

        if self.scrollable {
            el = el.scroll(ScrollSpec::default());
        }
        if self.center {
            el = el.center();
        }
        if let Some(bg) = self.bg {
            el = el.fill(bg);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el.children(self.children)
    }
}

/// Element Plus `Footer` layout region (`<el-footer>`).
///
/// Defaults match `var.scss`: `height = 60px`, horizontal padding `px = 20px`, `flex-shrink = 0`.
pub struct Footer {
    key: Option<String>,
    height: f32,
    px: f32,
    bg: Option<Color>,
    center: bool,
    children: Vec<El>,
}

impl Default for Footer {
    fn default() -> Self {
        Self::new()
    }
}

impl Footer {
    /// Creates a [`Footer`] with Element Plus default `height = 60.0` and `px = 20.0`.
    pub fn new() -> Self {
        Self {
            key: None,
            height: DEFAULT_FOOTER_HEIGHT,
            px: DEFAULT_FOOTER_PX,
            bg: None,
            center: false,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the footer height in logical pixels (default `60.0`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(0.0);
        self
    }

    /// Sets left and right padding in logical pixels (default `20.0`).
    pub fn px(mut self, px: f32) -> Self {
        self.px = px.max(0.0);
        self
    }

    /// Sets the background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Centers child elements on both axes.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the footer element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, true)
    }

    fn build_inner(self, cx: &UiCtx, parent_vertical: bool) -> El {
        let _ = cx.theme();
        let mut el = col()
            .role("contentinfo")
            .h(self.height)
            .px(self.px)
            .shrink_by(0.0)
            .min_w(0.0);
        if parent_vertical {
            el = el.w_full();
        }
        if self.center {
            el = el.center();
        }
        if let Some(bg) = self.bg {
            el = el.fill(bg);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, text};

    use ep_tokens::theme::ElTheme;

    use super::*;

    #[test]
    fn direction_auto_detects_header_and_footer_and_respects_override() {
        let plain = Container::new().aside(Aside::new()).main(Main::new());
        assert!(!plain.is_vertical());

        let with_header = Container::new().header(Header::new()).main(Main::new());
        assert!(with_header.is_vertical());

        let with_footer = Container::new().main(Main::new()).footer(Footer::new());
        assert!(with_footer.is_vertical());

        let forced_h = Container::new()
            .direction(ContainerDirection::Horizontal)
            .header(Header::new())
            .main(Main::new());
        assert!(!forced_h.is_vertical());

        let forced_v = Container::new()
            .direction(ContainerDirection::Vertical)
            .aside(Aside::new())
            .main(Main::new());
        assert!(forced_v.is_vertical());

        let manual_auto_v = Container::new().auto_vertical(true);
        assert!(manual_auto_v.is_vertical());
    }

    #[test]
    fn header_aside_main_footer_match_default_dimensions() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            Container::new()
                .key("root")
                .height(600.0)
                .header(Header::new().key("hdr").child(text("Header")))
                .container(
                    Container::new()
                        .key("body")
                        .aside(Aside::new().key("aside").child(text("Aside")))
                        .main(Main::new().key("main").child(text("Main"))),
                )
                .footer(Footer::new().key("ftr").child(text("Footer")))
                .build(&cx)
        }

        let mut rt = Runtime::new(St, view, (800.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;
        let hdr = rect_of("hdr");
        let aside = rect_of("aside");
        let main = rect_of("main");
        let ftr = rect_of("ftr");

        assert_eq!((hdr[2], hdr[3]), (800.0, DEFAULT_HEADER_HEIGHT));
        assert_eq!((ftr[2], ftr[3]), (800.0, DEFAULT_FOOTER_HEIGHT));
        assert_eq!((aside[2], aside[3]), (DEFAULT_ASIDE_WIDTH, 480.0));
        assert_eq!((main[2], main[3]), (500.0, 480.0));
        assert_eq!(hdr[1], 0.0);
        assert_eq!(aside[1], 60.0);
        assert_eq!(main[0], 300.0);
        assert_eq!(ftr[1], 540.0);
    }

    #[test]
    fn auto_height_layout_hm_and_hamf_do_not_collapse_main() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .w(800.0)
                .child(
                    Container::new()
                        .key("hm")
                        .header(Header::new().key("hm-h").child(text("H")))
                        .main(Main::new().key("hm-m").height(150.0).child(text("M")))
                        .build(&cx),
                )
                .child(
                    Container::new()
                        .key("hamf")
                        .header(Header::new().key("hamf-h").child(text("H")))
                        .container(
                            Container::new()
                                .key("hamf-row")
                                .aside(Aside::new().key("hamf-a").width(200.0).child(text("A")))
                                .container(
                                    Container::new()
                                        .key("hamf-col")
                                        .main(
                                            Main::new()
                                                .key("hamf-m")
                                                .height(150.0)
                                                .child(text("M")),
                                        )
                                        .footer(Footer::new().key("hamf-f").child(text("F"))),
                                ),
                        )
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (800.0, 800.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;
        assert_eq!(rect_of("hm-h")[3], 60.0);
        assert_eq!(rect_of("hm-m")[3], 150.0);
        assert_eq!(rect_of("hamf-a")[2], 200.0);
        assert_eq!(rect_of("hamf-a")[3], 210.0);
        assert_eq!((rect_of("hamf-m")[2], rect_of("hamf-m")[3]), (600.0, 150.0));
        assert_eq!((rect_of("hamf-f")[2], rect_of("hamf-f")[3]), (600.0, 60.0));
    }

    #[test]
    fn custom_dimensions_and_prebuilt_children_render_cleanly() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::dark());
            Container::new()
                .key("custom")
                .height(300.0)
                .header(Header::new().key("ch").height(48.0).px(12.0).child(text("Top")))
                .main(Main::new().key("cm").padding(16.0).child(text("Body")))
                .footer(Footer::new().key("cf").height(40.0).px(16.0).child(text("Bot")))
                .child(col().key("extra").h(12.0))
                .build(&cx)
        }

        let mut rt = Runtime::new(St, view, (640.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;
        assert_eq!(rect_of("ch")[3], 48.0);
        assert_eq!(rect_of("cf")[3], 40.0);
        assert_eq!(rect_of("cm")[3], 200.0);
    }
}
