//! `advanced_table` — the data grid.
//!
//! This mirrors the crate's own demo, so everything the widget can do is
//! reachable from here: three-level headers, frozen columns, sorting, column
//! reordering, row/column/cell selection, conditional cell styling, clipboard
//! export, and both overflow policies.
//!
//! The widget owns no data and no ordering. It renders the sort, selection, and
//! column order you hand it and reports what they should become — the only
//! arrangement that survives paging, filtering, or a server that sorts for you.

use std::collections::BTreeSet;

use iced::Widget;
use iced::widget::{button, checkbox, column, container, pick_list, row, text};
use iced::{Color, Element, Fill, Renderer, Right, Task, Theme};

use advanced_table::{
    CellPosition, CellStyle, Click, DataTable, Direction, HeaderNode, Overflow, Policy,
    SelectionMode, Sort, group, leaf, reorder, selection,
};

use material_theme::{checkbox as m3_checkbox, menu as m3_menu, pick_list as m3_pick_list};

use crate::m3;
use crate::ui::section;

/// Leaf columns carrying data. "Actions" holds buttons, so it is not one.
const DATA_COLUMNS: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    id: u32,
    first: &'static str,
    last: &'static str,
    q3_revenue: u32,
    q3_cost: u32,
    q4_revenue: u32,
    q4_cost: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowCount {
    Few,
    Many,
    Huge,
}

impl RowCount {
    const ALL: [RowCount; 3] = [RowCount::Few, RowCount::Many, RowCount::Huge];

    fn value(self) -> usize {
        match self {
            RowCount::Few => 3,
            RowCount::Many => 500,
            RowCount::Huge => 50_000,
        }
    }
}

impl std::fmt::Display for RowCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} rows", self.value())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverflowChoice {
    Scroll,
    Shrink,
}

impl OverflowChoice {
    const ALL: [OverflowChoice; 2] = [OverflowChoice::Scroll, OverflowChoice::Shrink];
}

impl std::fmt::Display for OverflowChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            OverflowChoice::Scroll => "Overflow: Scroll",
            OverflowChoice::Shrink => "Overflow: Shrink",
        })
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Open(u32),
    RowsChanged(RowCount),
    OverflowChanged(OverflowChoice),
    ToggleGroups(bool),
    ToggleStripes(bool),
    ToggleConditional(bool),
    ToggleCells(bool),
    ToggleSticky(bool),
    SortChanged(Option<Sort>),
    SelectionChanged(BTreeSet<usize>),
    ColumnsChanged(BTreeSet<usize>),
    CellsChanged(BTreeSet<CellPosition>),
    RightClicked(Click),
    Reordered(usize, usize),
    Copy,
}

#[derive(Debug)]
pub struct State {
    records: Vec<Record>,
    rows: RowCount,
    overflow: OverflowChoice,
    groups: bool,
    stripes: bool,
    conditional: bool,
    cells: bool,
    sticky: bool,
    /// Display position → logical column. Reordering permutes this; every index
    /// the widget hands back is a *display* position and is read through it
    /// before touching the data.
    order: Vec<usize>,
    sort: Option<Sort>,
    selected: BTreeSet<usize>,
    selected_columns: BTreeSet<usize>,
    selected_cells: BTreeSet<CellPosition>,
    status: String,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            records: Vec::new(),
            rows: RowCount::Many,
            overflow: OverflowChoice::Scroll,
            groups: true,
            stripes: true,
            conditional: true,
            cells: false,
            sticky: true,
            order: (0..8).collect(),
            sort: None,
            selected: BTreeSet::new(),
            selected_columns: BTreeSet::new(),
            selected_cells: BTreeSet::new(),
            status: String::from("no row clicked yet"),
        };

        state.regenerate();
        state
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Open(id) => self.status = format!("clicked row id {id}"),

            Message::RowsChanged(rows) => {
                self.rows = rows;
                self.selected.clear();
                self.regenerate();
            }

            Message::OverflowChanged(overflow) => self.overflow = overflow,
            Message::ToggleGroups(groups) => self.groups = groups,
            Message::ToggleStripes(stripes) => self.stripes = stripes,
            Message::ToggleConditional(conditional) => self.conditional = conditional,
            Message::ToggleSticky(sticky) => self.sticky = sticky,

            Message::ToggleCells(cells) => {
                self.cells = cells;
                self.selected_cells.clear();
            }

            Message::SortChanged(sort) => {
                self.sort = sort;

                self.status = match sort {
                    Some(sort) => format!("sorted by column {} ({:?})", sort.column, sort.direction),
                    None => "unsorted".to_owned(),
                };

                // Row indices are positional, so reordering the data re-points
                // every selected index at a different record. A real app would
                // key its selection by id; this drops it, which is at least
                // honest.
                self.selected.clear();
                self.resort();
            }

            Message::SelectionChanged(selection) => {
                self.status = match selection.len() {
                    0 => "nothing selected".to_owned(),
                    1 => format!("selected row {}", selection.iter().next().unwrap()),
                    n => format!(
                        "selected {n} rows ({}..={})",
                        selection.iter().next().unwrap(),
                        selection.iter().next_back().unwrap()
                    ),
                };

                self.selected = selection;
            }

            Message::ColumnsChanged(columns) => {
                self.status = format!("{} column(s) selected", columns.len());
                self.selected_columns = columns;
            }

            Message::CellsChanged(cells) => {
                self.status = match cells.len() {
                    0 => "no cells selected".to_owned(),
                    1 => {
                        let cell = cells.iter().next().unwrap();
                        format!("selected cell ({}, {})", cell.row, cell.column)
                    }
                    n => format!("selected {n} cells"),
                };

                self.selected_cells = cells;
            }

            Message::RightClicked(click) => {
                self.status = match (click.row, click.column) {
                    (Some(row), Some(column)) => format!("right-click on cell ({row}, {column})"),
                    (Some(row), None) => format!("right-click on row {row}'s gutter"),
                    (None, Some(column)) => format!("right-click on column {column}'s header"),
                    (None, None) => "right-click outside every cell".to_owned(),
                };
            }

            Message::Reordered(from, to) => {
                reorder(&mut self.order, from, to);

                // Column and cell selections are keyed by display position, so
                // after a permutation they point at different columns than the
                // user picked. Dropping them is honest; silently re-pointing
                // them is not.
                self.selected_columns.clear();
                self.selected_cells.clear();

                // The sort *follows its column*: work out where the moved
                // column ended up by applying the same permutation to an
                // identity list.
                if let Some(sort) = &mut self.sort {
                    let mut positions: Vec<usize> = (0..self.order.len()).collect();
                    reorder(&mut positions, from, to);

                    if let Some(now) = positions.iter().position(|was| *was == sort.column) {
                        sort.column = now;
                    }
                }

                self.status = format!("moved column {from} to {to}");
            }

            Message::Copy => {
                let text = self.clipboard_text();

                if !text.is_empty() {
                    self.status = format!("copied {} lines", text.lines().count());

                    return iced::clipboard::write(text).discard();
                }
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let controls = column![
            row![
                pick_list(Some(self.rows), RowCount::ALL, RowCount::to_string)
                    .on_select(Message::RowsChanged)
                    .style(m3_pick_list::outlined)
                    .menu_style(m3_menu::default),
                pick_list(
                    Some(self.overflow),
                    OverflowChoice::ALL,
                    OverflowChoice::to_string
                )
                .on_select(Message::OverflowChanged)
                .style(m3_pick_list::outlined)
                .menu_style(m3_menu::default),
            ]
            .spacing(12),
            row![
                toggle("Grouped headers", self.groups, Message::ToggleGroups),
                toggle("Stripes", self.stripes, Message::ToggleStripes),
                toggle("Conditional", self.conditional, Message::ToggleConditional),
            ]
            .spacing(16),
            row![
                toggle("Cell selection", self.cells, Message::ToggleCells),
                toggle("Sticky ID + Contact", self.sticky, Message::ToggleSticky),
            ]
            .spacing(16),
        ]
        .spacing(10);

        column![
            section(
                "Controls",
                "Every switch the widget offers. `Overflow::Scroll` keeps column \
                 widths and grows a horizontal bar; `Shrink` compresses them \
                 toward their minimums instead, leaving Fixed columns alone.",
                controls,
            ),
            section(
                "Table",
                "Sort from a header's arrow — three clicks cycle ascending, \
                 descending, unsorted — and click a header anywhere else to \
                 select its column. Drag a header sideways to reorder it within \
                 its group, drag a column edge to resize, and use the gutter at \
                 either edge to select rows. Ctrl+C copies the selection as \
                 tab-separated text. The first two top-level columns are frozen: \
                 scroll sideways to find the seam.",
                container(self.table()).height(460).width(Fill),
            ),
            section(
                "Reported",
                "Everything the table hands back, which this page then applies \
                 to its own data.",
                column![
                    text(&self.status),
                    text(format!("leaf order: {:?}", self.order)).size(13),
                ]
                .spacing(4),
            ),
        ]
        .spacing(16)
        .boxed()
    }

    fn table(&self) -> Element<'_, Message> {
        // Sticky is applied to the first two *top-level* nodes whatever they
        // now are, which keeps the frozen run leading.
        let headers: Vec<_> = if self.groups {
            self.grouped_headers()
        } else {
            self.order
                .iter()
                .map(|logical| self.column_header(*logical))
                .collect()
        }
        .into_iter()
        .enumerate()
        .map(|(index, node)| pin(node, self.sticky && index < 2))
        .collect();

        let stripes = self.stripes;
        let conditional = self.conditional;
        let records = &self.records;
        let order = self.order.clone();
        let cell_order = self.order.clone();

        let mut table = DataTable::new(headers)
            .rows(&self.records, move |record, column| {
                match cell_order[column] {
                    0 => text(record.id).boxed(),
                    1 => text(record.first).boxed(),
                    2 => text(record.last).boxed(),
                    3 => money(record.q3_revenue),
                    4 => money(record.q3_cost),
                    5 => money(record.q4_revenue),
                    6 => money(record.q4_cost),
                    // An interactive cell. Clicking this while scrolled a long
                    // way down is the real test of the cursor translation.
                    _ => button(text("Open").size(12))
                        .padding([2, 8])
                        .on_press(Message::Open(record.id))
                        .boxed(),
                }
            })
            .selection(
                SelectionMode::Multiple,
                &self.selected,
                Message::SelectionChanged,
            )
            .column_selection(
                SelectionMode::Multiple,
                &self.selected_columns,
                Message::ColumnsChanged,
            )
            .sorting(self.sort, Message::SortChanged)
            .on_right_click(Message::RightClicked)
            .on_copy(|| Message::Copy)
            .on_reorder(Message::Reordered)
            .overflow(match self.overflow {
                OverflowChoice::Scroll => Overflow::Scroll,
                OverflowChoice::Shrink => Overflow::Shrink,
            })
            .vertical_scroll(Policy::Auto)
            .horizontal_scroll(Policy::Auto)
            .spacing(1.0_f32)
            .min_row_height(30.0)
            .height(Fill)
            .style(move |theme| {
                let mut style = m3::table::material(theme);

                if !stripes {
                    style.alternate_row_background = None;
                }

                style
            })
            // The answer to "how do I style one column conditionally?". Note
            // the condition is not really about the column — it is about the
            // *value*, which the widget never sees. So the hook hands back
            // coordinates and we look the record up ourselves, exactly as the
            // `rows` view function above does.
            .cell_style(move |theme, cell| {
                if !conditional {
                    return CellStyle::default();
                }

                let Some(record) = records.get(cell.row) else {
                    return CellStyle::default();
                };

                let (revenue, cost) = match order[cell.column] {
                    3 | 4 => (record.q3_revenue, record.q3_cost),
                    5 | 6 => (record.q4_revenue, record.q4_cost),
                    _ => return CellStyle::default(),
                };

                let scheme = material_theme::scheme_for(theme);
                let profitable = revenue > cost * 2;

                match order[cell.column] {
                    // Revenue: color alone, so the number still reads as a
                    // number rather than as a badge.
                    3 | 5 if profitable => CellStyle::default().color(scheme.primary),
                    // Cost: color plus a wash, to show a cell background
                    // composing with the stripes and the selection highlight.
                    // Translucent on purpose — an opaque fill here would hide
                    // the row selection underneath it.
                    4 | 6 if !profitable => {
                        CellStyle::default().color(scheme.error).background(Color {
                            a: 0.15,
                            ..scheme.error
                        })
                    }
                    _ => CellStyle::default(),
                }
            });

        // Left off entirely when the toggle is down, so "does enabling this
        // take row selection away?" can be answered by flipping one checkbox:
        // with it on, only the gutters still select a row.
        if self.cells {
            table = table.cell_selection(
                SelectionMode::Multiple,
                &self.selected_cells,
                Message::CellsChanged,
            );
        }

        table.boxed()
    }

    /// One leaf header, by **logical** column. Reordering never changes these;
    /// it only changes the order they are emitted in.
    fn column_header(&self, logical: usize) -> HeaderNode<'_, Message, Theme, Renderer> {
        match logical {
            0 => leaf(text("ID")).fixed(70.0).align(Right).sortable(),
            1 => leaf(text("First")).fill(1).sortable(),
            2 => leaf(text("Last")).fill(2).sortable(),
            3..=6 => {
                let flat = ["Q3 Revenue", "Q3 Cost", "Q4 Revenue", "Q4 Cost"][logical - 3];
                let nested = ["Revenue", "Cost", "Revenue", "Cost"][logical - 3];

                leaf(text(if self.groups { nested } else { flat }))
                    .align(Right)
                    .sortable()
            }
            // Buttons, so nothing to sort by.
            _ => leaf(text("Actions")).fixed(110.0),
        }
    }

    /// Rebuilds the three-level header from `order`.
    ///
    /// Works by scanning for *consecutive* runs sharing a parent. That is sound
    /// precisely because the widget only ever reports sibling moves, which is
    /// what keeps a group's columns adjacent — a group whose leaves were
    /// scattered would have no rectangle to draw its label in.
    fn grouped_headers(&self) -> Vec<HeaderNode<'_, Message, Theme, Renderer>> {
        fn top(logical: usize) -> Option<&'static str> {
            match logical {
                1 | 2 => Some("Contact"),
                3..=6 => Some("Financials (Restated, Unaudited)"),
                _ => None,
            }
        }

        fn quarter(logical: usize) -> &'static str {
            if logical <= 4 { "Q3" } else { "Q4" }
        }

        let runs = |slice: &[usize], key: &dyn Fn(usize) -> Option<&'static str>| {
            let mut out: Vec<(Option<&'static str>, Vec<usize>)> = Vec::new();

            for logical in slice {
                let k = key(*logical);

                match out.last_mut() {
                    Some((last, run)) if *last == k && k.is_some() => run.push(*logical),
                    _ => out.push((k, vec![*logical])),
                }
            }

            out
        };

        runs(&self.order, &top)
            .into_iter()
            .flat_map(|(name, run)| match name {
                None => run
                    .into_iter()
                    .map(|logical| self.column_header(logical))
                    .collect::<Vec<_>>(),

                // Three levels: the restated banner, the quarters under it, and
                // the revenue/cost leaves under those.
                Some(name) if name.starts_with("Financials") => {
                    let quarters = runs(&run, &|logical| Some(quarter(logical)))
                        .into_iter()
                        .map(|(q, leaves)| {
                            group(
                                text(q.unwrap_or_default()),
                                leaves
                                    .into_iter()
                                    .map(|logical| self.column_header(logical))
                                    .collect::<Vec<_>>(),
                            )
                        })
                        .collect::<Vec<_>>();

                    vec![group(text(name), quarters)]
                }

                Some(name) => vec![group(
                    text(name),
                    run.into_iter()
                        .map(|logical| self.column_header(logical))
                        .collect::<Vec<_>>(),
                )],
            })
            .collect()
    }

    fn regenerate(&mut self) {
        const FIRST: [&str; 8] = [
            "Ada", "Grace", "Alan", "Barbara", "Edsger", "Margaret", "Ken", "Radia",
        ];

        // A deliberately long value, to prove Fit columns size to content and
        // that a wide cell does not drag its neighbours along with it.
        const LAST: [&str; 8] = [
            "Lovelace",
            "Hopper",
            "Turing",
            "Liskov",
            "Dijkstra-van-der-Meulen",
            "Hamilton",
            "Thompson",
            "Perlman",
        ];

        self.records = (0..self.rows.value())
            .map(|i| Record {
                id: i as u32 + 1,
                first: FIRST[i % FIRST.len()],
                last: LAST[i % LAST.len()],
                q3_revenue: ((i * 7919) % 90_000 + 10_000) as u32,
                q3_cost: ((i * 4241) % 40_000 + 5_000) as u32,
                q4_revenue: ((i * 6673) % 90_000 + 10_000) as u32,
                q4_cost: ((i * 3499) % 40_000 + 5_000) as u32,
            })
            .collect();

        self.resort();
    }

    /// The table reports what the sort should become; putting the rows in that
    /// order is this page's job. `sort.column` is a leaf column index, which is
    /// the same index the `rows` view function matches on — so the two `match`es
    /// line up one to one.
    fn resort(&mut self) {
        let Some(sort) = self.sort else {
            self.records.sort_by_key(|record| record.id);
            return;
        };

        self.records.sort_by(|a, b| {
            let ordering = match self.order.get(sort.column).copied().unwrap_or(sort.column) {
                0 => a.id.cmp(&b.id),
                1 => a.first.cmp(b.first),
                2 => a.last.cmp(b.last),
                3 => a.q3_revenue.cmp(&b.q3_revenue),
                4 => a.q3_cost.cmp(&b.q3_cost),
                5 => a.q4_revenue.cmp(&b.q4_revenue),
                6 => a.q4_cost.cmp(&b.q4_cost),
                _ => std::cmp::Ordering::Equal,
            };

            match sort.direction {
                Direction::Ascending => ordering,
                Direction::Descending => ordering.reverse(),
            }
        });
    }

    /// One cell's value as text. The table never sees these — it only holds the
    /// `Element` built from them — so producing them for the clipboard is
    /// necessarily this page's job.
    fn value(&self, row: usize, column: usize) -> String {
        let Some(record) = self.records.get(row) else {
            return String::new();
        };

        match self.order.get(column).copied().unwrap_or(column) {
            0 => record.id.to_string(),
            1 => record.first.to_string(),
            2 => record.last.to_string(),
            3 => record.q3_revenue.to_string(),
            4 => record.q3_cost.to_string(),
            5 => record.q4_revenue.to_string(),
            6 => record.q4_cost.to_string(),
            _ => String::new(),
        }
    }

    /// Whatever is selected, as the tab/newline text a spreadsheet pastes.
    fn clipboard_text(&self) -> String {
        let rows: Vec<Vec<String>> = if !self.selected_cells.is_empty() {
            // `grid` squares a ragged Ctrl-clicked selection off into the
            // rectangle a paste needs, marking the holes.
            selection::grid(&self.selected_cells)
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|cell| cell.map(|c| self.value(c.row, c.column)).unwrap_or_default())
                        .collect()
                })
                .collect()
        } else if !self.selected.is_empty() {
            // A whole row means every column of it.
            self.selected
                .iter()
                .map(|row| (0..DATA_COLUMNS).map(|c| self.value(*row, c)).collect())
                .collect()
        } else if !self.selected_columns.is_empty() {
            (0..self.records.len())
                .map(|row| {
                    self.selected_columns
                        .iter()
                        .map(|column| self.value(row, *column))
                        .collect()
                })
                .collect()
        } else {
            Vec::new()
        };

        rows.into_iter()
            .map(|row| row.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn money(value: u32) -> Element<'static, Message> {
    text(format!("${value}")).font(iced::Font::MONOSPACE).boxed()
}

fn toggle(
    label: &'static str,
    value: bool,
    on_toggle: fn(bool) -> Message,
) -> Element<'static, Message> {
    checkbox(value)
        .label(label)
        .on_toggle(on_toggle)
        .style(m3_checkbox::primary)
        .boxed()
}

/// `.sticky()` is a builder, so toggling it needs a conditional rather than a
/// chained call. A free function rather than a closure: closure lifetime
/// inference ties the argument and the return value to different regions and
/// then refuses to unify them.
fn pin<Message, Theme, Renderer>(
    node: HeaderNode<'_, Message, Theme, Renderer>,
    sticky: bool,
) -> HeaderNode<'_, Message, Theme, Renderer> {
    if sticky { node.sticky() } else { node }
}
