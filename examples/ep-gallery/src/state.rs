//! Reactive gallery state, Element Plus presets, open token/locale extensions, and CLI/scene setup.

use std::rc::Rc;

use element_plus_rune::locale::{CustomLocale, ElLocale, is_zh_cn_tag};
use element_plus_rune::prelude::*;
use element_plus_rune::theme::{
    ConfigProvider as ThemeConfigProvider, CustomToken, DensityProfile, ElTheme,
};
use rune::{Color, TextEdit};

use crate::routes::find_route;

/// Official Element Plus `2.14.10` semantic primary swatches exposed in the top toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PrimaryPreset {
    #[default]
    Blue,
    Success,
    Warning,
    Danger,
    Info,
}

impl PrimaryPreset {
    pub const ALL: [Self; 5] = [
        Self::Blue,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
    ];

    pub const fn hex_value(self) -> u32 {
        match self {
            Self::Blue => 0x409EFF,
            Self::Success => 0x67C23A,
            Self::Warning => 0xE6A23C,
            Self::Danger => 0xF56C6C,
            Self::Info => 0x909399,
        }
    }

    pub fn color(self) -> Color {
        hex(self.hex_value())
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Blue => "Primary (#409EFF)",
            Self::Success => "Success (#67C23A)",
            Self::Warning => "Warning (#E6A23C)",
            Self::Danger => "Danger (#F56C6C)",
            Self::Info => "Info (#909399)",
        }
    }

    pub const fn short_hex(self) -> &'static str {
        match self {
            Self::Blue => "#409EFF",
            Self::Success => "#67C23A",
            Self::Warning => "#E6A23C",
            Self::Danger => "#F56C6C",
            Self::Info => "#909399",
        }
    }
}

/// Custom derived tokens demonstrating open `CustomToken` registration on `ElTheme`.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryChromeTokens {
    pub density_label: &'static str,
    pub density_short: &'static str,
    pub hero_tint: Color,
    pub code_bg: Color,
}

impl CustomToken for GalleryChromeTokens {
    fn derive(theme: &ElTheme) -> Self {
        let (density_label, density_short) = match theme.density {
            DensityProfile::Standard => ("Standard (32px)", "Std"),
            DensityProfile::Compact => ("Compact (28px)", "Cmp"),
            DensityProfile::DesktopCompact => ("DesktopCompact (26px)", "DC"),
            DensityProfile::IdeDense => ("IdeDense (24px)", "IDE"),
        };
        Self {
            density_label,
            density_short,
            hero_tint: if theme.dark {
                theme.bg_color_overlay
            } else {
                theme.primary.light_9
            },
            code_bg: theme.fill_color_light,
        }
    }
}

/// Custom shell locale pack demonstrating open `CustomLocale` extension via `cx.locale_ext::<T>()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GalleryShellLocale {
    pub overview_subtitle: &'static str,
    pub search_routes_placeholder: &'static str,
    pub search_icons_placeholder: &'static str,
    pub planned_title: &'static str,
    pub planned_hint: &'static str,
    pub back_to_overview: &'static str,
    pub mobile_nav_title: &'static str,
    pub api_table_heading: &'static str,
    pub copied_prefix: &'static str,
    pub click_to_copy: &'static str,
    pub wave_matrix_heading: &'static str,
    pub light_label: &'static str,
    pub dark_label: &'static str,
    pub wave0_badge: &'static str,
}

impl CustomLocale for GalleryShellLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self {
                overview_subtitle: "基于 Rune 原生 GPU 渲染的 Element Plus 2.14.10 组件库",
                search_routes_placeholder: "筛选组件（名称或路径）...",
                search_icons_placeholder: "搜索官方图标（如 search、ArrowDown）...",
                planned_title: "该组件已纳入路线图",
                planned_hint: "当前为 Wave 0 基础设施与核心样例切片；后续波次将按官方规范逐一实现并纳入 parity 校验。",
                back_to_overview: "返回组件总览",
                mobile_nav_title: "组件导航",
                api_table_heading: "API 参考",
                copied_prefix: "已复制",
                click_to_copy: "点击图标即可复制名称",
                wave_matrix_heading: "官方 7 大分类 · 82 个文档页面",
                light_label: "亮色",
                dark_label: "暗色",
                wave0_badge: "已上线",
            }
        } else {
            Self {
                overview_subtitle: "Native GPU-rendered Element Plus 2.14.10 component library for Rune",
                search_routes_placeholder: "Filter components by name or slug...",
                search_icons_placeholder: "Search official icons (e.g. search, ArrowDown)...",
                planned_title: "Scheduled on the Roadmap",
                planned_hint: "This route is registered for a subsequent wave and will ship with full interactive parity tests.",
                back_to_overview: "Back to Overview",
                mobile_nav_title: "Navigation",
                api_table_heading: "API Reference",
                copied_prefix: "Copied",
                click_to_copy: "Click any icon tile to copy its name",
                wave_matrix_heading: "7 Official Categories · 82 Component Docs",
                light_label: "Light",
                dark_label: "Dark",
                wave0_badge: "Live",
            }
        }
    }
}

/// Complete reactive state owned by `ep-gallery`.
pub struct GalleryState {
    // Global theme & runtime handles
    pub dark: bool,
    pub preset: PrimaryPreset,
    pub size: ComponentSize,
    pub density: DensityProfile,
    pub border_radius: f32,
    pub locale: ElLocale,
    pub store: WidgetStore,
    pub text_edits: TextEditPool,
    pub host: Rc<dyn DesktopHost>,
    #[cfg(not(target_arch = "wasm32"))]
    pub host_handle: Rc<RuneNativeHost<GalleryState>>,
    #[cfg(target_arch = "wasm32")]
    pub host_handle: Rc<NoopHost>,

    // Navigation & responsive state
    pub active_route: String,
    pub mobile_nav_open: bool,
    pub isolate_demo: Option<String>,
    pub isolate_slug: Option<String>,
    pub pending_sider_scroll: Option<String>,
    pub last_window_pointer: Option<(f32, f32)>,

    // Overview & Icon doc states
    pub overview_search: TextEdit,
    pub icon_search: TextEdit,
    pub last_copied_icon: Option<String>,
    pub icon_copy_count: usize,

    // Button doc interactive states
    pub btn_loading: bool,
    pub btn_group_vertical: bool,
    pub btn_click_count: usize,
    pub btn_last_action: String,

    // ConfigProvider doc interactive states
    pub cfg_nested_dark: bool,
    pub cfg_zh: bool,
    pub cfg_size: ComponentSize,
    pub cfg_density: DensityProfile,
    pub cfg_primary: PrimaryPreset,
    pub cfg_auto_insert_space: bool,
    pub cfg_plain: bool,
    pub cfg_round: bool,
    pub cfg_text: bool,
    pub cfg_dashed: bool,
    pub cfg_btn_type: usize,

    // Optional live token tuning panel (`--features dev-knobs`)
    #[cfg(feature = "dev-knobs")]
    pub knobs: rune_knobs::Knobs,
}

#[cfg(feature = "dev-knobs")]
pub(crate) const KNOB_FONT_SIZE: rune_knobs::Knob =
    rune_knobs::Knob::new("fontSize", 12.0, 20.0, 14.0)
        .step(1.0)
        .about("Element Plus seed fontSize (px)");
#[cfg(feature = "dev-knobs")]
pub(crate) const KNOB_RADIUS: rune_knobs::Knob =
    rune_knobs::Knob::new("borderRadius", 0.0, 16.0, 4.0)
        .step(1.0)
        .about("Element Plus seed borderRadius (px)");
#[cfg(feature = "dev-knobs")]
pub(crate) const KNOB_CTRL_H: rune_knobs::Knob =
    rune_knobs::Knob::new("controlHeight", 24.0, 44.0, 32.0)
        .step(1.0)
        .about("Element Plus seed controlHeight (px)");
#[cfg(feature = "dev-knobs")]
pub(crate) const KNOB_GROUPS: &[rune_knobs::Group] = &[rune_knobs::Group::new(
    "Element Plus Seed Tokens",
    "ep-gal-shell",
    &[KNOB_FONT_SIZE, KNOB_RADIUS, KNOB_CTRL_H],
)];

impl GalleryState {
    /// Resolves the active [`ElTheme`] with registered [`GalleryChromeTokens`].
    pub fn theme(&self) -> ElTheme {
        #[allow(unused_mut)]
        let mut cp = ThemeConfigProvider::new()
            .primary(self.preset.color())
            .dark(self.dark)
            .density(self.density)
            .border_radius(self.border_radius)
            .component_size(self.size)
            .register_token::<GalleryChromeTokens>();
        #[cfg(feature = "dev-knobs")]
        {
            if self.knobs.values.contains_key(KNOB_FONT_SIZE.name) {
                cp = cp.font_size(self.knobs.get(&KNOB_FONT_SIZE));
            }
            if self.knobs.values.contains_key(KNOB_RADIUS.name) {
                cp = cp.border_radius(self.knobs.get(&KNOB_RADIUS));
            }
            if self.knobs.values.contains_key(KNOB_CTRL_H.name) {
                cp = cp.control_height(self.knobs.get(&KNOB_CTRL_H));
            }
        }
        cp.resolve()
    }

    pub fn knobs_side_room(&self) -> f32 {
        #[cfg(feature = "dev-knobs")]
        {
            self.knobs.side_room()
        }
        #[cfg(not(feature = "dev-knobs"))]
        {
            0.0
        }
    }

    pub fn toggle_dark(&mut self) {
        self.dark = !self.dark;
    }

    pub fn cycle_size(&mut self) {
        self.size = match self.size {
            ComponentSize::Large => ComponentSize::Default,
            ComponentSize::Default => ComponentSize::Small,
            ComponentSize::Small => ComponentSize::Large,
        };
    }

    pub fn cycle_density(&mut self) {
        self.density = match self.density {
            DensityProfile::Standard => DensityProfile::Compact,
            DensityProfile::Compact => DensityProfile::DesktopCompact,
            DensityProfile::DesktopCompact => DensityProfile::IdeDense,
            DensityProfile::IdeDense => DensityProfile::Standard,
        };
    }

    pub fn toggle_locale(&mut self) {
        if is_zh_cn_tag(self.locale.lang_tag()) {
            self.set_locale_tag("en-US");
        } else {
            self.set_locale_tag("zh-CN");
        }
    }

    pub fn set_locale_tag(&mut self, tag: &str) {
        if is_zh_cn_tag(tag) {
            self.locale = ElLocale::zh_cn();
            rune::text::set_language(Some("zh-CN"));
        } else {
            self.locale = ElLocale::en_us();
            rune::text::set_language(Some("en-US"));
        }
    }

    pub fn open_route(&mut self, slug: &str) {
        let canon = slug.trim().trim_start_matches('/').to_ascii_lowercase();
        let target = find_route(&canon).map(|r| r.slug).unwrap_or("overview");
        self.active_route = target.to_owned();
        self.mobile_nav_open = false;
        self.pending_sider_scroll = Some(format!("ep-sider-item-{target}"));
        self.text_edits.gc_stale(&self.store);
    }

    pub fn record_button_click(&mut self, label: impl Into<String>) {
        self.btn_click_count += 1;
        self.btn_last_action = label.into();
    }

    pub fn copy_icon_name(&mut self, name: &str) {
        let _ = self.host.write_clipboard_text(name);
        self.last_copied_icon = Some(name.to_owned());
        self.icon_copy_count += 1;
    }

    pub fn is_zh(&self) -> bool {
        is_zh_cn_tag(self.locale.lang_tag())
    }
}

/// Constructs a clean default state with zero global caches.
pub fn base_state() -> GalleryState {
    #[cfg(not(target_arch = "wasm32"))]
    let host_handle = Rc::new(RuneNativeHost::<GalleryState>::new());
    #[cfg(target_arch = "wasm32")]
    let host_handle = Rc::new(NoopHost);
    GalleryState {
        dark: false,
        preset: PrimaryPreset::Blue,
        size: ComponentSize::Default,
        density: DensityProfile::Standard,
        border_radius: 4.0,
        locale: ElLocale::en_us(),
        store: WidgetStore::new(),
        text_edits: TextEditPool::new(),
        host: Rc::clone(&host_handle) as Rc<dyn DesktopHost>,
        host_handle,

        active_route: "overview".into(),
        mobile_nav_open: false,
        isolate_demo: None,
        isolate_slug: None,
        pending_sider_scroll: None,
        last_window_pointer: None,

        overview_search: TextEdit::default(),
        icon_search: TextEdit::default(),
        last_copied_icon: None,
        icon_copy_count: 0,

        btn_loading: false,
        btn_group_vertical: false,
        btn_click_count: 0,
        btn_last_action: "None".into(),

        cfg_nested_dark: true,
        cfg_zh: true,
        cfg_size: ComponentSize::Default,
        cfg_density: DensityProfile::Standard,
        cfg_primary: PrimaryPreset::Success,
        cfg_auto_insert_space: true,
        cfg_plain: false,
        cfg_round: true,
        cfg_text: false,
        cfg_dashed: false,
        cfg_btn_type: 1,

        #[cfg(feature = "dev-knobs")]
        knobs: rune_knobs::Knobs::default(),
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function epGalleryQuery(name) {
    if (typeof window === 'undefined' || !window.location) return undefined;
    const v = new URLSearchParams(window.location.search).get(name);
    return v === null ? undefined : v;
}
export function epBrowserLang() {
    if (typeof navigator === 'undefined') return '';
    return navigator.language || '';
}
")]
extern "C" {
    #[wasm_bindgen(js_name = epGalleryQuery)]
    fn js_gallery_query(name: &str) -> Option<String>;
    #[wasm_bindgen(js_name = epBrowserLang)]
    fn js_browser_lang() -> String;
}

/// Initializes gallery state deterministically from CLI flags (`--scene`, `--component`, `--demo`,
/// `--dark`, `--locale`, `--zh`, `--en`, `--compact`, `--ide-dense`, `--knobs`) while leaving
/// Rune's built-in `--snap`, `--script`, `--strip`, `--crop`, `--size` flags intact.
pub fn init_state() -> GalleryState {
    let mut s = base_state();
    let args = rune::tooling::extra_args();
    let mut i = 0;
    let mut scene_arg: Option<String> = None;
    let mut comp_arg: Option<String> = None;
    let mut demo_arg: Option<String> = None;
    let mut locale_arg: Option<String> = None;
    #[cfg(feature = "dev-knobs")]
    let mut open_knobs = false;

    while i < args.len() {
        match args[i].as_str() {
            "--scene" => {
                if let Some(val) = args.get(i + 1) {
                    scene_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--scene=") => {
                scene_arg = Some(arg.trim_start_matches("--scene=").to_owned());
            }
            "--component" | "--page" => {
                if let Some(val) = args.get(i + 1) {
                    comp_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--component=") => {
                comp_arg = Some(arg.trim_start_matches("--component=").to_owned());
            }
            arg if arg.starts_with("--page=") => {
                comp_arg = Some(arg.trim_start_matches("--page=").to_owned());
            }
            "--demo" => {
                if let Some(val) = args.get(i + 1) {
                    demo_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--demo=") => {
                demo_arg = Some(arg.trim_start_matches("--demo=").to_owned());
            }
            "--locale" => {
                if let Some(val) = args.get(i + 1) {
                    locale_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--locale=") => {
                locale_arg = Some(arg.trim_start_matches("--locale=").to_owned());
            }
            "--zh" => locale_arg = Some("zh-CN".to_owned()),
            "--en" => locale_arg = Some("en-US".to_owned()),
            "--dark" => s.dark = true,
            "--compact" => s.density = DensityProfile::Compact,
            "--ide-dense" => s.density = DensityProfile::IdeDense,
            "--component-size" => {
                if let Some(val) = args.get(i + 1) {
                    s.size = parse_component_size(val);
                    i += 1;
                }
            }
            arg if arg.starts_with("--component-size=") => {
                s.size = parse_component_size(arg.trim_start_matches("--component-size="));
            }
            "--knobs" => {
                #[cfg(feature = "dev-knobs")]
                {
                    open_knobs = true;
                }
            }
            // Skip arguments owned by Rune's window/snapshot harness (`--size`, `--snap`, `--script`, `--strip`, `--crop`).
            "--size" | "--snap" | "--script" | "--strip" | "--crop" => {
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    #[cfg(target_arch = "wasm32")]
    {
        let truthy = |v: &str| {
            !matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "0" | "false" | "no" | "off"
            )
        };
        if let Some(v) = js_gallery_query("scene").filter(|v| !v.is_empty()) {
            scene_arg = Some(v);
        }
        if let Some(v) = js_gallery_query("component").filter(|v| !v.is_empty()) {
            comp_arg = Some(v);
        }
        if let Some(v) = js_gallery_query("demo").filter(|v| !v.is_empty()) {
            demo_arg = Some(v);
        }
        if let Some(v) = js_gallery_query("locale").filter(|v| !v.is_empty()) {
            locale_arg = Some(v);
        } else {
            let bl = js_browser_lang();
            if !bl.is_empty() {
                locale_arg = Some(bl);
            }
        }
        if let Some(v) = js_gallery_query("dark") {
            s.dark = truthy(&v);
        }
    }

    if let Some(scene_name) = scene_arg
        && let Some((_, setup)) = SCENES.iter().find(|(name, _)| *name == scene_name)
    {
        setup(&mut s);
    }
    if let Some(loc) = locale_arg {
        s.set_locale_tag(&loc);
    }
    if let Some(comp) = comp_arg {
        s.open_route(&comp);
    }
    if let Some(raw) = demo_arg {
        if let Some((slug, id)) = raw.split_once('/') {
            s.isolate_slug = Some(slug.to_owned());
            s.open_route(slug);
            s.isolate_demo = Some(id.to_owned());
        } else {
            if let Some(slug) = crate::docs::find_demo_slug(&raw) {
                s.isolate_slug = Some(slug.clone());
                s.open_route(&slug);
            }
            s.isolate_demo = Some(raw);
        }
    }
    #[cfg(feature = "dev-knobs")]
    if open_knobs {
        s.knobs.show();
    }
    s
}

fn parse_component_size(raw: &str) -> ComponentSize {
    match raw.trim().to_ascii_lowercase().as_str() {
        "large" | "lg" | "l" => ComponentSize::Large,
        "small" | "sm" | "s" => ComponentSize::Small,
        _ => ComponentSize::Default,
    }
}

type GalleryScene = (&'static str, fn(&mut GalleryState));

/// Deterministic `--scene` presets for live preview and automated `--snap` captures.
pub static SCENES: &[GalleryScene] = &[
    ("overview", |s| s.open_route("overview")),
    ("dark", |s| {
        s.dark = true;
        s.open_route("overview");
    }),
    ("button", |s| s.open_route("button")),
    ("button-dark", |s| {
        s.dark = true;
        s.open_route("button");
    }),
    ("icon", |s| s.open_route("icon")),
    ("icon-dark", |s| {
        s.dark = true;
        s.open_route("icon");
    }),
    ("config-provider", |s| s.open_route("config-provider")),
    ("config-provider-dark", |s| {
        s.dark = true;
        s.open_route("config-provider");
    }),
    ("compact", |s| {
        s.density = DensityProfile::Compact;
        s.open_route("button");
    }),
    ("ide-dense", |s| {
        s.density = DensityProfile::IdeDense;
        s.open_route("button");
    }),
    ("zh-cn", |s| {
        s.set_locale_tag("zh-CN");
        s.open_route("overview");
    }),
    ("en-us", |s| {
        s.set_locale_tag("en-US");
        s.open_route("overview");
    }),
    ("isolate", |_| {}),
];
