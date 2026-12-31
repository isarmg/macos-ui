//! Gallery Lists & Scroll section: tables, virtual lists, trees, tabs, and split panes.

use super::*;

impl GalleryApp {
    pub(super) fn render_lists_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let selected_id = self.state.selected_document_id;
        let docs = self.state.filtered_documents();

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("ListItem · Active 蓝 / Inactive 灰选中态与平滑滚动"),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!("共 {} 项（点击顶栏「模拟失焦」验证蓝变灰）", docs.len())),
                    ),
            )
            .child({
                let e_tbl = cx.entity().clone();
                let e_sort = cx.entity().clone();
                let rows = self.table.sorted_rows();
                let leaf_name = self.table.selected;
                let selected_index = rows.iter().position(|row| row.name == leaf_name);

                let e_tab_sel = cx.entity().clone();
                let e_tab_close = cx.entity().clone();
                let e_tab_add = cx.entity().clone();
                let e_split = cx.entity().clone();

                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        TabBar::new("demo-doc-tabs", self.doc_tabs.clone(), self.active_doc_tab.clone(), chosen_height(25))
                            .on_select(move |id, _, cx| {
                                let id = id.clone();
                                e_tab_sel.update(cx, |this, cx| {
                                    this.active_doc_tab = id.clone();
                                    this.last_action_log = format!("TabBar 切换: {}", id).into();
                                    cx.notify();
                                });
                            })
                            .on_close(move |id, _, cx| {
                                let id = id.clone();
                                e_tab_close.update(cx, |this, cx| {
                                    if this.doc_tabs.len() > 1 {
                                        this.doc_tabs.retain(|t| t.id != id);
                                        if this.active_doc_tab == id
                                            && let Some(first) = this.doc_tabs.first()
                                        {
                                            this.active_doc_tab = first.id.clone();
                                        }
                                        cx.notify();
                                    }
                                });
                            })
                            .on_add(move |_, cx| {
                                e_tab_add.update(cx, |this, cx| {
                                    let seq = this.next_tab_seq;
                                    this.next_tab_seq += 1;
                                    let new_id: SharedString = format!("tab-new-{}", seq).into();
                                    this.doc_tabs.push(TabBarItem::new(
                                        new_id.clone(),
                                        format!("untitled_{}.rs", seq),
                                    ));
                                    this.active_doc_tab = new_id;
                                    cx.notify();
                                });
                            })
                            .on_reorder({
                                let e_tab_re = cx.entity().clone();
                                move |from, to, _, cx| {
                                    e_tab_re.update(cx, |this, cx| {
                                        reorder_slice(&mut this.doc_tabs, from, to);
                                        this.last_action_log =
                                            format!("TabBar 拖拽排序: #{} → #{}", from + 1, to + 1)
                                                .into();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        div().h(px((176.0 * tokens.typography.scale.factor()).round())).child(
                            SplitPane::new("demo-split-pane", self.split_pane_width)
                                .min_leading(px(180.0))
                                .max_leading(px(520.0))
                                .on_resize(move |w, _, cx| {
                                    e_split.update(cx, |this, cx| {
                                        this.split_pane_width = w;
                                        cx.notify();
                                    });
                                })
                                .leading({
                                    let e_multi = cx.entity().clone();
                                    let e_col_w = cx.entity().clone();
                                    let date_col_w = self.table_date_col_w;
                                    let size_col_w = self.table_size_col_w;
                                    let split_w = f32::from(self.split_pane_width);
                                    let selected_indices: BTreeSet<usize> = rows
                                        .iter()
                                        .enumerate()
                                        .filter_map(|(i, r)| {
                                            self.table_selected_names.contains(r.name).then_some(i)
                                        })
                                        .collect();
                                    TableView::new(
                                        "demo-table-view",
                                        [
                                            TableColumn::flex("名称"),
                                            TableColumn::fixed("状态", date_col_w),
                                            TableColumn::fixed("大小", size_col_w).align_right(),
                                        ],
                                        rows.iter().map(|row| {
                                            let is_ok = row.synced;
                                            let badge_lbl = if is_ok { "已同步" } else { "草稿" };
                                            row.to_table_row().cell_widget(1, move |_, _, _| {
                                                let b = Badge::new(badge_lbl, chosen_height(20));
                                                if is_ok {
                                                    b.success().into_any_element()
                                                } else {
                                                    b.accent().into_any_element()
                                                }
                                            })
                                        }),
                                    )
                                    .selected_index(selected_index)
                                    .selected_indices(selected_indices)
                                    .sort_column(self.table.column, self.table.ascending)
                                    .max_height(px(148.0))
                                    .resizable(true)
                                    .on_column_resize(move |col_idx, w, _, cx| {
                                        e_col_w.update(cx, |this, cx| {
                                            let wf = f32::from(w);
                                            if col_idx == 1 {
                                                let max_w = (split_w
                                                    - f32::from(this.table_size_col_w)
                                                    - 72.0)
                                                    .max(64.0);
                                                this.table_date_col_w = px(wf.clamp(64.0, max_w));
                                                cx.notify();
                                            } else if col_idx == 2 {
                                                let max_w = (split_w
                                                    - f32::from(this.table_date_col_w)
                                                    - 72.0)
                                                    .max(56.0);
                                                this.table_size_col_w = px(wf.clamp(56.0, max_w));
                                                cx.notify();
                                            }
                                        });
                                    })
                                    .on_multi_select(move |set, _, cx| {
                                        e_multi.update(cx, |this, cx| {
                                            this.table_selected_names = set
                                                .iter()
                                                .filter_map(|&i| rows.get(i).map(|r| r.name))
                                                .collect();
                                            if !this.table_selected_names.contains(this.table.selected)
                                                && let Some(&first_name) =
                                                    this.table_selected_names.iter().next()
                                            {
                                                this.table.selected = first_name;
                                            }
                                            this.last_action_log = format!(
                                                "TableView 多选: {} 行（支持 Ctrl/Shift）",
                                                this.table_selected_names.len()
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                                    .on_select(move |idx, _, cx| {
                                        e_tbl.update(cx, |this, cx| {
                                            if let Some(row) = rows.get(idx) {
                                                this.table.selected = row.name;
                                                cx.notify();
                                            }
                                        });
                                    })
                                    .on_sort(move |column, _, cx| {
                                        e_sort.update(cx, |this, cx| {
                                            this.table.sort_by(column);
                                            cx.notify();
                                        });
                                    })
                                })
                                .trailing(
                                    div()
                                        .relative()
                                        .size_full()
                                        .p(px(12.0))
                                        .rounded(tokens.radius.card)
                                        .flex()
                                        .flex_col()
                                        .justify_between()
                                        .child(continuous_layer(
                                            tokens.corner(tokens.radius.card),
                                            Some(tokens.surface.l1_subtle),
                                            Some((tokens.border.subtle, grid.hairline())),
                                            None,
                                        ))
                                        .child(
                                            div()
                                                .relative()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .text_size(tokens.typography.body_sm)
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .child(leaf_name),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(tokens.typography.caption)
                                                        .text_color(tokens.text.secondary)
                                                        .child("拖动左侧 1px 分割线实时调整 SplitPane 面板宽度。"),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .relative()
                                                .text_size(tokens.typography.caption)
                                                .text_color(tokens.text.tertiary)
                                                .child(format!(
                                                    "左栏宽度: {:.0}px",
                                                    f32::from(self.split_pane_width)
                                                )),
                                        ),
                                ),
                        ),
                    )
                    .child({
                        let e_pb = cx.entity().clone();
                        PathBar::new(
                            "demo-path-bar",
                            ["Macintosh HD", "sarmg", "macos-ui", "crates", leaf_name],
                            chosen_height(25),
                        )
                        .on_navigate(move |idx, _, cx| {
                            e_pb.update(cx, |this, cx| {
                                this.last_action_log = format!("PathBar 跳转至层级 #{}", idx).into();
                                cx.notify();
                            });
                        })
                    })
            })
            .child(Separator::horizontal())
            .child({
                let e_vl = cx.entity().clone();
                let e_tr_sel = cx.entity().clone();
                let e_tr_tog = cx.entity().clone();
                let e_bc = cx.entity().clone();
                let e_pg = cx.entity().clone();
                let sel_vl = self.virtual_selected;
                let tokens_vl = tokens.clone();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .child(
                                Breadcrumb::new(
                                    "demo-breadcrumb",
                                    [
                                        BreadcrumbItem::new("home", "工作区").icon(IconName::Folder),
                                        BreadcrumbItem::new("crates", "crates"),
                                        BreadcrumbItem::new("ui-kit", "ui-kit"),
                                        BreadcrumbItem::new("collection", "collection"),
                                        BreadcrumbItem::new("vl", "virtual_list.rs")
                                            .icon(IconName::Document),
                                    ],
                                )
                                .max_visible(4)
                                .on_select(move |id, _, cx| {
                                    e_bc.update(cx, |this, cx| {
                                        this.last_action_log =
                                            format!("Breadcrumb 跳转: {}", id).into();
                                        cx.notify();
                                    });
                                }),
                            )
                            .child(
                                Pagination::new(
                                    "demo-pagination",
                                    self.pagination_page,
                                    12,
                                    chosen_height(25),
                                )
                                .on_change(move |page, _, cx| {
                                    e_pg.update(cx, |this, cx| {
                                        this.pagination_page = page;
                                        this.last_action_log =
                                            format!("Pagination 切换至第 {} 页", page).into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(260.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(tokens.typography.caption)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("VirtualList · 10,000 行按需虚拟化渲染（支持方向键）"),
                                    )
                                    .child(
                                        VirtualList::new("demo-virtual-list", 10_000, move |idx, is_sel, _, _| {
                                            let fg = if is_sel {
                                                tokens_vl.control.selection_text
                                            } else {
                                                tokens_vl.text.primary
                                            };
                                            let sub_fg = if is_sel {
                                                tokens_vl.control.selection_text.opacity(0.8)
                                            } else {
                                                tokens_vl.text.tertiary
                                            };
                                            let e_click = e_vl.clone();
                                            div()
                                                .id(format!("vl-row-{}", idx))
                                                .h(px(28.0))
                                                .w_full()
                                                .px(px(10.0))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .when(is_sel, |r| r.bg(tokens_vl.control.selection_bg))
                                                .on_click(move |_, _, cx| {
                                                    e_click.update(cx, |this, cx| {
                                                        this.virtual_selected = Some(idx);
                                                        this.last_action_log = format!(
                                                            "VirtualList 选中第 #{} 行",
                                                            idx + 1
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    });
                                                })
                                                .child(
                                                    div()
                                                        .text_size(tokens_vl.typography.body_sm)
                                                        .text_color(fg)
                                                        .child(format!("事件日志条目 #{:05}", idx + 1)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(tokens_vl.typography.caption1)
                                                        .text_color(sub_fg)
                                                        .child(format!("{} ms", (idx * 7) % 120 + 4)),
                                                )
                                                .into_any_element()
                                        })
                                        .height(px(168.0))
                                        .selected_index(sel_vl)
                                        .on_select({
                                            let e_vl_k = cx.entity().clone();
                                            move |idx, _, cx| {
                                                e_vl_k.update(cx, |this, cx| {
                                                    this.virtual_selected = Some(idx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(240.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(tokens.typography.caption)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("TreeView · 独立多选层级树（支持方向键展开/折叠）"),
                                    )
                                    .child(
                                        TreeView::new("demo-tree-view", self.tree_nodes.clone())
                                        .expanded_ids(self.tree_expanded.clone())
                                        .selected_ids(self.tree_selected.clone())
                                        .on_toggle(move |id, exp, _, cx| {
                                            e_tr_tog.update(cx, |this, cx| {
                                                if exp {
                                                    this.tree_expanded.insert(id);
                                                } else {
                                                    this.tree_expanded.remove(&id);
                                                }
                                                cx.notify();
                                            });
                                        })
                                        .on_select(move |set, _, cx| {
                                            e_tr_sel.update(cx, |this, cx| {
                                                this.tree_selected = set;
                                                this.last_action_log = format!(
                                                    "TreeView 选中 {} 项",
                                                    this.tree_selected.len()
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        })
                                        .on_move({
                                            let e_tr_mv = cx.entity().clone();
                                            move |from, to, _, cx| {
                                                e_tr_mv.update(cx, |this, cx| {
                                                    fn take_node(
                                                        nodes: &mut Vec<TreeNode>,
                                                        id: &str,
                                                    ) -> Option<TreeNode> {
                                                        if let Some(pos) = nodes
                                                            .iter()
                                                            .position(|n| n.id.as_ref() == id)
                                                        {
                                                            return Some(nodes.remove(pos));
                                                        }
                                                        for node in nodes.iter_mut() {
                                                            if let Some(found) =
                                                                take_node(&mut node.children, id)
                                                            {
                                                                return Some(found);
                                                            }
                                                        }
                                                        None
                                                    }
                                                    fn insert_after_or_into(
                                                        nodes: &mut Vec<TreeNode>,
                                                        target_id: &str,
                                                        moving: TreeNode,
                                                    ) -> Result<(), TreeNode> {
                                                        if let Some(pos) = nodes
                                                            .iter()
                                                            .position(|n| n.id.as_ref() == target_id)
                                                        {
                                                            if !nodes[pos].children.is_empty() {
                                                                nodes[pos].children.push(moving);
                                                            } else {
                                                                nodes.insert(pos + 1, moving);
                                                            }
                                                            return Ok(());
                                                        }
                                                        let mut item = moving;
                                                        for node in nodes.iter_mut() {
                                                            match insert_after_or_into(
                                                                &mut node.children,
                                                                target_id,
                                                                item,
                                                            ) {
                                                                Ok(()) => return Ok(()),
                                                                Err(back) => item = back,
                                                            }
                                                        }
                                                        Err(item)
                                                    }
                                                    if let Some(moving) =
                                                        take_node(&mut this.tree_nodes, from.as_ref())
                                                    {
                                                        if let Err(back) = insert_after_or_into(
                                                            &mut this.tree_nodes,
                                                            to.as_ref(),
                                                            moving,
                                                        ) {
                                                            this.tree_nodes.push(back);
                                                        }
                                                        this.tree_expanded.insert(to.clone());
                                                    }
                                                    this.last_action_log = format!(
                                                        "TreeView 拖拽重排: {} → {}",
                                                        from, to
                                                    )
                                                    .into();
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    ),
                            ),
                    )
                    .child({
                        let e_ms = cx.entity().clone();
                        let ratios = self.multi_pane_ratios.clone();
                        let pane_card = |label: &str, pct: f32| {
                            div()
                                .size_full()
                                .p(px(10.0))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(tokens.text.primary)
                                        .child(label.to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption1)
                                        .text_color(tokens.text.tertiary)
                                        .child(format!("{:.0}% 宽度", pct * 100.0)),
                                )
                                .into_any_element()
                        };
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("MultiSplitPane · 三栏比例工作台（拖拽任意分割线调整）"),
                            )
                            .child(
                                l1_card(&tokens, grid)
                                    .w_full()
                                    .h(px(76.0))
                                    .overflow_hidden()
                                    .child(
                                        MultiSplitPane::new(
                                            "demo-multi-split",
                                            [
                                                pane_card("导航栏", ratios.first().copied().unwrap_or(0.28)),
                                                pane_card("主编辑区", ratios.get(1).copied().unwrap_or(0.44)),
                                                pane_card("检查器", ratios.get(2).copied().unwrap_or(0.28)),
                                            ],
                                            ratios,
                                        )
                                        .on_resize(move |next, _, cx| {
                                            e_ms.update(cx, |this, cx| {
                                                this.multi_pane_ratios = next;
                                                cx.notify();
                                            });
                                        }),
                                    ),
                            )
                    })
            })
            .child(Separator::horizontal())
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(320.0))
                    .child(
                        div()
                            .id("gallery-doc-list")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.list_scroll)
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .children(docs.into_iter().map(|doc| {
                                        let id = doc.id;
                                        let title = doc.title.clone();
                                        let subtitle = doc.subtitle.clone();
                                        let badge = doc.badge.clone();
                                        let entity = cx.entity().clone();

                                        ListItem::new(format!("doc-row-{}", id), title.clone())
                                            .subtitle(subtitle)
                                            .badge(badge)
                                            .selected(selected_id == Some(id))
                                            .on_click(move |_, _, cx| {
                                                let t = title.clone();
                                                entity.update(cx, |this, cx| {
                                                    this.state.dispatch(AppCommand::SelectDocument(id));
                                                    this.last_action_log =
                                                        format!("选中列表项: {}", t).into();
                                                    cx.notify();
                                                });
                                            })
                                    })),
                            ),
                    )
                    .child(
                        OverlayScrollbar::vertical(&self.list_scroll).id("gallery-doc-scrollbar"),
                    ),
            )
    }
}
