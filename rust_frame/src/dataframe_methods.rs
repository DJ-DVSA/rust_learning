use crate::dataframe::dataframe_build::DataFrame;

impl DataFrame {
    // Column count
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    // Row count
    pub fn row_count(&self) -> usize {
        if let Some(first) = self.columns.first() {
            first.col_type.len()
        } else {
            0
        }
    }

    // Column names
    pub fn column_names(&self) -> Vec<String> {
        self.columns.iter().map(|col| col.name.clone()).collect()
    }


} // impl DataFrame