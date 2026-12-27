//! Pure domain state and deterministic reducer.

use crate::command::AppCommand;
use crate::preferences::UserPreferences;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarSection {
    Overview,
    Controls,
    InputsAndIme,
    ListsAndScroll,
    Overlays,
    DpiAndHairline,
}

impl SidebarSection {
    pub const ALL: &'static [SidebarSection] = &[
        Self::Overview,
        Self::Controls,
        Self::InputsAndIme,
        Self::ListsAndScroll,
        Self::Overlays,
        Self::DpiAndHairline,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Controls => "Buttons & Segmented",
            Self::InputsAndIme => "TextField & IME",
            Self::ListsAndScroll => "List & Scroll",
            Self::Overlays => "Popover & Modal",
            Self::DpiAndHairline => "DPI & Hairline Grid",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Overview => "三层语义表面 L0 / L1 / L2 与窗口失焦态",
            Self::Controls => "22–28px 紧凑密度控件与 150ms 滑块微动效",
            Self::InputsAndIme => "中英文无衬线回退、中文 IME 候选框与 Focus Ring",
            Self::ListsAndScroll => "Active 蓝 / Inactive 灰选中态与触控板/滚轮滚动",
            Self::Overlays => "L2 微高光内描边悬浮层、锚定翻转与焦点陷阱",
            Self::DpiAndHairline => "100% / 125% / 150% 物理像素 1px 发丝线与同心圆角",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentItem {
    pub id: u64,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub preferences: UserPreferences,
    pub active_section: SidebarSection,
    pub selected_document_id: Option<u64>,
    pub search_query: String,
    pub documents: Vec<DocumentItem>,
    next_id: u64,
}

impl Default for AppState {
    fn default() -> Self {
        let documents = vec![
            DocumentItem {
                id: 1,
                title: "Design Tokens — Apple HIG 语义色板".into(),
                subtitle: "Light / Dark / Inactive 三维正交解析，自动适配 Mica 透出与失焦降饱和".into(),
                badge: "L0/L1/L2".into(),
            },
            DocumentItem {
                id: 2,
                title: "Windows 11 Custom Titlebar & Snap Layouts".into(),
                subtitle: "右上角原生命中测试控制区与 DWMWA_SYSTEMBACKDROP_TYPE Mica 材质".into(),
                badge: "Win11".into(),
            },
            DocumentItem {
                id: 3,
                title: "Physical Pixel Grid — 125% / 150% DPI 校准".into(),
                subtitle: "hairline(scale) = 1.0 / scale_factor 保证 1 物理像素锐利分割线".into(),
                badge: "1px".into(),
            },
            DocumentItem {
                id: 4,
                title: "Apple 统一字体栈与中文 IME 候选框".into(),
                subtitle: "全平台统一 SF Pro Text / SF Pro Display / PingFang SC / SF Mono 与预编辑态".into(),
                badge: "IME".into(),
            },
            DocumentItem {
                id: 5,
                title: "Concentric Corner Radius — 严格同心圆角".into(),
                subtitle: "R_inner = max(0, R_outer - inset) 消除嵌套容器月牙形缝隙".into(),
                badge: "Geometry".into(),
            },
            DocumentItem {
                id: 6,
                title: "Focus Ring & Keyboard Traversal".into(),
                subtitle: "仅在键盘 Tab 导航时显现的 3px 柔和光晕，复用 gpui-base 无障碍语义".into(),
                badge: "A11y".into(),
            },
            DocumentItem {
                id: 7,
                title: "Restrained Motion — 120–180ms 微动效".into(),
                subtitle: "克制的桌面响应节奏，自动遵循系统 Reduce Motion 设置".into(),
                badge: "150ms".into(),
            },
            DocumentItem {
                id: 8,
                title: "Cross-Platform Evolution — 迈向 macOS".into(),
                subtitle: "隔离在 ui-platform 中的交通灯安全区、Vibrancy 与原生顶部菜单栏".into(),
                badge: "Phase 2".into(),
            },
        ];
        Self {
            preferences: UserPreferences::desktop_default(),
            active_section: SidebarSection::Overview,
            selected_document_id: Some(1),
            search_query: String::new(),
            documents,
            next_id: 9,
        }
    }
}

impl AppState {
    pub fn dispatch(&mut self, command: AppCommand) {
        match command {
            AppCommand::SelectSection(section) => {
                self.active_section = section;
            }
            AppCommand::SelectDocument(id) => {
                if self.documents.iter().any(|doc| doc.id == id) {
                    self.selected_document_id = Some(id);
                }
            }
            AppCommand::CreateDocument { title, tag } => {
                let id = self.next_id;
                self.next_id += 1;
                self.documents.insert(
                    0,
                    DocumentItem {
                        id,
                        title,
                        subtitle: "新建项目 — 用于验证列表更新、焦点迁移与选中态".into(),
                        badge: tag,
                    },
                );
                self.selected_document_id = Some(id);
            }
            AppCommand::SetSearchQuery(query) => {
                self.search_query = query;
            }
            AppCommand::SetAppearance(appearance) => {
                self.preferences.appearance = appearance;
            }
            AppCommand::SetBackdrop(backdrop) => {
                self.preferences.backdrop = backdrop;
            }
            AppCommand::ToggleSidebar => {
                self.preferences.sidebar_visible = !self.preferences.sidebar_visible;
            }
            AppCommand::ToggleSimulatedInactive => {
                self.preferences.simulate_inactive = !self.preferences.simulate_inactive;
            }
        }
    }

    pub fn filtered_documents(&self) -> Vec<&DocumentItem> {
        let q = self.search_query.trim().to_lowercase();
        if q.is_empty() {
            return self.documents.iter().collect();
        }
        self.documents
            .iter()
            .filter(|doc| {
                doc.title.to_lowercase().contains(&q)
                    || doc.subtitle.to_lowercase().contains(&q)
                    || doc.badge.to_lowercase().contains(&q)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::{AppearancePreference, BackdropPreference};

    #[test]
    fn reducer_updates_section_and_documents() {
        let mut state = AppState::default();
        assert_eq!(state.active_section, SidebarSection::Overview);

        state.dispatch(AppCommand::SelectSection(SidebarSection::Controls));
        assert_eq!(state.active_section, SidebarSection::Controls);

        state.dispatch(AppCommand::CreateDocument {
            title: "测试中文文档".into(),
            tag: "New".into(),
        });
        assert_eq!(state.selected_document_id, Some(9));
        assert_eq!(state.documents[0].title, "测试中文文档");
    }

    #[test]
    fn search_filters_case_insensitively() {
        let mut state = AppState::default();
        state.dispatch(AppCommand::SetSearchQuery("mica".into()));
        let hits = state.filtered_documents();
        assert_eq!(hits.len(), 2);
    }

    #[test]
    fn preferences_toggle_cleanly() {
        let mut state = AppState::default();
        state.dispatch(AppCommand::SetAppearance(AppearancePreference::Dark));
        state.dispatch(AppCommand::SetBackdrop(BackdropPreference::MicaAlt));
        state.dispatch(AppCommand::ToggleSimulatedInactive);

        assert_eq!(state.preferences.appearance, AppearancePreference::Dark);
        assert_eq!(state.preferences.backdrop, BackdropPreference::MicaAlt);
        assert!(state.preferences.simulate_inactive);
    }
}
