use ui_kit::{FinderTagColor, TableRow};

#[derive(Clone, Copy)]
pub(super) struct FileRow {
    pub name: &'static str,
    pub synced: bool,
    time: &'static str,
    tenths_kb: u16,
    tag: FinderTagColor,
}

impl FileRow {
    pub fn to_table_row(self) -> TableRow {
        let size = format!("{}.{} KB", self.tenths_kb / 10, self.tenths_kb % 10);
        TableRow::new(
            self.name,
            [self.name.to_owned(), format!("今天 {}", self.time), size],
        )
        .tag(self.tag)
    }
}

const FILES: [FileRow; 5] = [
    FileRow {
        name: "continuous_corner.rs",
        synced: true,
        time: "22:36",
        tenths_kb: 158,
        tag: FinderTagColor::Orange,
    },
    FileRow {
        name: "palette.rs",
        synced: false,
        time: "23:14",
        tenths_kb: 142,
        tag: FinderTagColor::Purple,
    },
    FileRow {
        name: "popup_button.rs",
        synced: true,
        time: "00:05",
        tenths_kb: 68,
        tag: FinderTagColor::Blue,
    },
    FileRow {
        name: "traffic_lights.rs",
        synced: false,
        time: "23:01",
        tenths_kb: 64,
        tag: FinderTagColor::Red,
    },
    FileRow {
        name: "windows.rs",
        synced: true,
        time: "22:18",
        tenths_kb: 71,
        tag: FinderTagColor::Green,
    },
];

pub(super) struct FileTable {
    pub selected: &'static str,
    pub column: usize,
    pub ascending: bool,
}

impl Default for FileTable {
    fn default() -> Self {
        Self {
            selected: "palette.rs",
            column: 0,
            ascending: true,
        }
    }
}

impl FileTable {
    pub fn sort_by(&mut self, column: usize) {
        self.ascending = column != self.column || !self.ascending;
        self.column = column;
    }

    pub fn sorted_rows(&self) -> [FileRow; FILES.len()] {
        let mut rows = FILES;
        rows.sort_by(|a, b| {
            let order = match self.column {
                // Sort by sync status ("已同步" first, then "草稿"), breaking ties by name.
                1 => b.synced.cmp(&a.synced).then_with(|| a.name.cmp(b.name)),
                2 => a.tenths_kb.cmp(&b.tenths_kb),
                _ => a.name.cmp(b.name),
            };
            if self.ascending {
                order
            } else {
                order.reverse()
            }
        });
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_direction_and_keeps_selection_by_name() {
        let mut table = FileTable::default();
        table.sort_by(0);
        assert_eq!(table.sorted_rows()[0].name, "windows.rs");
        assert_eq!(table.sorted_rows()[3].name, table.selected);
        table.sort_by(1);
        assert!(table.sorted_rows()[0].synced);
        assert!(!table.sorted_rows()[4].synced);
        table.sort_by(2);
        assert_eq!(
            table.sorted_rows().map(|r| r.tenths_kb),
            [64, 68, 71, 142, 158]
        );
        table.sort_by(2);
        assert_eq!(table.sorted_rows()[0].tenths_kb, 158);
        assert_eq!(table.selected, "palette.rs");
    }
}
